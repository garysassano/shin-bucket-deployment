use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use futures_util::StreamExt;
use tokio::time::Instant;
use tracing::warn;

use crate::aws::AwsError;
use crate::aws::s3::{
    DeleteErrorEntry, DeleteObjectTarget, ListObjectsV2Output,
    contains_xml_1_0_illegal_control_char,
};
use crate::deployment::{DeploymentManifest, DeploymentRequest, Filters, PutObjectRetryOptions};
use crate::diagnostics::DeploymentStats;
use crate::namespace::{
    BucketOwnerTags, key_is_excluded, namespace_list_prefix, read_bucket_owner_tags,
};
use crate::request::strip_destination_prefix;
use crate::state::AppState;

use super::retry::{RetryCoordinator, RetryDiagnostics, is_retryable_http_status};

const MAX_RETAINED_DELETION_KEY_BYTES: usize = 4 * 1024 * 1024;
/// Up to this many keys are deleted with one `DeleteObject` request each. S3 works through
/// the keys of a `DeleteObjects` request almost one after another (16 keys take about
/// 250 ms), while a single delete takes about 20 ms and DELETE requests are free.
const SINGLE_DELETE_MAX_KEYS: usize = 1_000;
const SINGLE_DELETE_CONCURRENCY: usize = 64;
/// Larger cleanups batch keys so they stay below the per-prefix S3 request rate.
const DELETE_OBJECTS_BATCH_KEYS: usize = 250;
const DELETE_OBJECTS_CONCURRENCY: usize = 16;

pub(super) struct DestinationPlan {
    pub(super) objects: HashMap<String, DestinationObject>,
    current_stale: DeletionCandidates,
    previous_stale: DeletionCandidates,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DestinationObject {
    pub(super) etag: Option<String>,
    pub(super) size: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum DestinationWritePrecondition {
    IfMatch(String),
    IfNoneMatch,
}

struct DestinationRecordContext<'a> {
    protected_namespace: Option<&'a str>,
    filters: &'a Filters,
    manifest: &'a DeploymentManifest,
    detect_stale_candidates: bool,
}

enum DeletionCandidates {
    Complete { keys: Vec<String>, bytes: usize },
    Overflow,
}

impl Default for DeletionCandidates {
    fn default() -> Self {
        Self::Complete {
            keys: Vec::new(),
            bytes: 0,
        }
    }
}

impl DeletionCandidates {
    fn retain(&mut self, key: &str) {
        let Self::Complete { keys, bytes } = self else {
            return;
        };
        let retained_bytes = key.len().saturating_add(size_of::<String>());
        let Some(next_bytes) = bytes.checked_add(retained_bytes) else {
            *self = Self::Overflow;
            return;
        };
        if next_bytes > MAX_RETAINED_DELETION_KEY_BYTES {
            // Oversized namespaces are re-listed after transfer so planning never
            // retains an unbounded set of stale keys.
            *self = Self::Overflow;
            return;
        }
        keys.push(key.to_string());
        *bytes = next_bytes;
    }

    fn has_candidates(&self) -> bool {
        match self {
            Self::Complete { keys, .. } => !keys.is_empty(),
            Self::Overflow => true,
        }
    }

    fn keys(&self) -> Option<&[String]> {
        match self {
            Self::Complete { keys, .. } => Some(keys),
            Self::Overflow => None,
        }
    }
}

/// Which stale-cleanup legs were measured, and for how long.
///
/// Attribution is decided where the work happens rather than in one window around
/// both legs: a shared listing scan cannot be split, but two retained-key deletes
/// can, and collapsing them lost the previous-namespace span entirely. Returning the
/// spans instead of recording them inline keeps the split assertable in tests, where
/// a replayed delete completes in well under a millisecond and every duration would
/// otherwise round to zero.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct StaleDeletionTimings {
    current: Option<Duration>,
    previous: Option<Duration>,
}

struct UnplannedDeletionContext<'a> {
    bucket: &'a str,
    list_prefix: Option<&'a str>,
    strip_prefix: &'a str,
    protected_namespace: Option<&'a str>,
    filters: Option<&'a Filters>,
    manifest: &'a DeploymentManifest,
    stats: &'a DeploymentStats,
    delete_current_stale: bool,
    previous_namespace: Option<&'a str>,
}

pub(super) struct StaleCleanupContext<'a> {
    pub(super) request: &'a DeploymentRequest,
    pub(super) protected_prefix: Option<&'a str>,
    pub(super) previous_cleanup_prefix: Option<&'a str>,
    pub(super) filters: &'a Filters,
    pub(super) manifest: &'a DeploymentManifest,
    pub(super) destination_plan: &'a DestinationPlan,
    pub(super) preloaded_owner_tags: Option<Result<BucketOwnerTags>>,
    pub(super) stats: &'a DeploymentStats,
    pub(super) work_deadline: Instant,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum GuardedDeleteOutcome {
    Retained,
    Deleted { objects: u64, elapsed: Duration },
}

pub(crate) struct GuardedDeleteContext<'a> {
    pub(crate) bucket: &'a str,
    pub(crate) prefix: &'a str,
    pub(crate) excluded_prefix: Option<&'a str>,
    pub(crate) current_owner_id: &'a str,
    pub(crate) stats: Option<&'a DeploymentStats>,
    pub(crate) retry: &'a PutObjectRetryOptions,
    pub(crate) work_deadline: Instant,
}

pub(crate) async fn guarded_delete_namespace(
    state: &AppState,
    context: GuardedDeleteContext<'_>,
) -> Result<GuardedDeleteOutcome> {
    let owner_tags = read_bucket_owner_tags(state, context.bucket).await?;
    if owner_tags.has_competing_owner(
        context.prefix,
        context.excluded_prefix,
        context.current_owner_id,
    ) {
        return Ok(GuardedDeleteOutcome::Retained);
    }

    let started = std::time::Instant::now();
    let objects = delete_namespace(
        state,
        context.bucket,
        context.prefix,
        context.excluded_prefix,
        context.stats,
        context.retry,
        context.work_deadline,
    )
    .await?;
    Ok(GuardedDeleteOutcome::Deleted {
        objects,
        elapsed: started.elapsed(),
    })
}

async fn delete_namespace(
    state: &AppState,
    bucket: &str,
    prefix: &str,
    excluded_prefix: Option<&str>,
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    work_deadline: Instant,
) -> Result<u64> {
    let list_prefix = namespace_list_prefix(prefix);
    let excluded_prefix = excluded_prefix.and_then(namespace_list_prefix);
    delete_listed_objects(
        state,
        bucket,
        list_prefix.as_deref(),
        stats,
        retry,
        work_deadline,
        |key| !key_is_excluded(key, excluded_prefix.as_deref()),
    )
    .await
}

/// Fetches the first `ListObjectsV2` page for the destination namespace so `s3::deploy`
/// can overlap that network RTT with source archive planning.
pub(super) async fn fetch_first_destination_page(
    state: &AppState,
    bucket: &str,
    list_prefix: Option<&str>,
) -> Result<Option<ListPage>> {
    let mut pager = DestinationListPager::new(state, bucket, list_prefix);
    pager.next_page().await
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn plan_destination_with_first_page(
    state: &AppState,
    request: &DeploymentRequest,
    protected_prefix: Option<&str>,
    previous_cleanup_prefix: Option<&str>,
    filters: &Filters,
    manifest: &DeploymentManifest,
    stats: &DeploymentStats,
    first_page: Option<ListPage>,
) -> Result<DestinationPlan> {
    let list_prefix = namespace_list_prefix(&request.dest_bucket_prefix);
    let strip_prefix = list_prefix.as_deref().unwrap_or("");
    let protected_namespace = protected_prefix.and_then(namespace_list_prefix);
    let previous_cleanup_namespace = previous_cleanup_prefix.and_then(namespace_list_prefix);
    let mut objects = HashMap::new();
    let mut listed_objects = 0_u64;
    let mut current_stale = DeletionCandidates::default();
    let mut previous_stale = DeletionCandidates::default();

    let Some(first_page) = first_page else {
        stats.add_destination_objects(0);
        stats.set_destination_metadata_retained(0);
        return Ok(DestinationPlan {
            objects,
            current_stale,
            previous_stale,
        });
    };

    let first_page_last_key = first_page
        .contents
        .last()
        .and_then(|object| object.key.clone());
    let first_page_truncated = first_page.is_truncated;

    process_destination_list_page(
        &first_page,
        strip_prefix,
        protected_namespace.as_deref(),
        previous_cleanup_namespace.as_deref(),
        filters,
        manifest,
        request.delete_stale_objects_on_deployment,
        stats,
        &mut listed_objects,
        &mut objects,
        &mut current_stale,
        &mut previous_stale,
    );

    if first_page_truncated && let Some(cursor) = first_page_last_key {
        let mut pages = futures_util::stream::select_all(
            listing_segments_after(list_prefix.as_deref(), manifest, Some(&cursor))
                .into_iter()
                .map(|(start_after, upper_bound)| {
                    DestinationListPager::segment(
                        state,
                        &request.dest_bucket_name,
                        list_prefix.as_deref(),
                        start_after,
                        upper_bound,
                    )
                    .into_pages()
                }),
        );

        while let Some(response) = pages.next().await.transpose()? {
            process_destination_list_page(
                &response,
                strip_prefix,
                protected_namespace.as_deref(),
                previous_cleanup_namespace.as_deref(),
                filters,
                manifest,
                request.delete_stale_objects_on_deployment,
                stats,
                &mut listed_objects,
                &mut objects,
                &mut current_stale,
                &mut previous_stale,
            );
        }
    }

    stats.add_destination_objects(listed_objects);
    stats.set_destination_metadata_retained(objects.len() as u64);

    Ok(DestinationPlan {
        objects,
        current_stale,
        previous_stale,
    })
}

#[cfg(test)]
pub(super) async fn plan_destination(
    state: &AppState,
    request: &DeploymentRequest,
    protected_prefix: Option<&str>,
    previous_cleanup_prefix: Option<&str>,
    filters: &Filters,
    manifest: &DeploymentManifest,
    stats: &DeploymentStats,
) -> Result<DestinationPlan> {
    let list_prefix = namespace_list_prefix(&request.dest_bucket_prefix);
    let strip_prefix = list_prefix.as_deref().unwrap_or("");
    let protected_namespace = protected_prefix.and_then(namespace_list_prefix);
    let previous_cleanup_namespace = previous_cleanup_prefix.and_then(namespace_list_prefix);
    let mut objects = HashMap::new();
    let mut listed_objects = 0_u64;
    let mut current_stale = DeletionCandidates::default();
    let mut previous_stale = DeletionCandidates::default();
    let mut pages = futures_util::stream::select_all(
        listing_segments(list_prefix.as_deref(), manifest)
            .into_iter()
            .map(|(start_after, upper_bound)| {
                DestinationListPager::segment(
                    state,
                    &request.dest_bucket_name,
                    list_prefix.as_deref(),
                    start_after,
                    upper_bound,
                )
                .into_pages()
            }),
    );

    while let Some(response) = pages.next().await.transpose()? {
        process_destination_list_page(
            &response,
            strip_prefix,
            protected_namespace.as_deref(),
            previous_cleanup_namespace.as_deref(),
            filters,
            manifest,
            request.delete_stale_objects_on_deployment,
            stats,
            &mut listed_objects,
            &mut objects,
            &mut current_stale,
            &mut previous_stale,
        );
    }

    stats.add_destination_objects(listed_objects);
    stats.set_destination_metadata_retained(objects.len() as u64);

    Ok(DestinationPlan {
        objects,
        current_stale,
        previous_stale,
    })
}

#[allow(clippy::too_many_arguments)]
fn process_destination_list_page(
    response: &ListPage,
    strip_prefix: &str,
    protected_namespace: Option<&str>,
    previous_cleanup_namespace: Option<&str>,
    filters: &Filters,
    manifest: &DeploymentManifest,
    detect_stale_candidates: bool,
    stats: &DeploymentStats,
    listed_objects: &mut u64,
    objects: &mut HashMap<String, DestinationObject>,
    current_stale: &mut DeletionCandidates,
    previous_stale: &mut DeletionCandidates,
) {
    stats.record_destination_page_objects(response.contents.len() as u64);
    *listed_objects = listed_objects.saturating_add(response.contents.len() as u64);

    for object in &response.contents {
        let Some(key) = object.key.as_deref() else {
            continue;
        };
        let relative_key = strip_destination_prefix(strip_prefix, key);
        let current_key_is_stale = record_destination_object(
            key,
            relative_key,
            object.etag.as_deref(),
            object.size,
            DestinationRecordContext {
                protected_namespace,
                filters,
                manifest,
                detect_stale_candidates,
            },
            objects,
        );
        if current_key_is_stale {
            current_stale.retain(key);
        }
        if !relative_key.is_empty()
            && previous_cleanup_namespace.is_some_and(|prefix| key.starts_with(prefix))
            && !manifest.contains_key(relative_key)
        {
            previous_stale.retain(key);
        }
    }
}

/// Manifest keys per concurrent listing range. `ListObjectsV2` latency grows with the keys
/// returned (about 75 ms for 1,000 keys and 30 ms for 250), so several small ranges finish
/// well before one full page.
const LISTING_SEGMENT_MANIFEST_KEYS: usize = 250;
const MAX_LISTING_SEGMENTS: usize = 16;

#[cfg(test)]
fn listing_segments(
    list_prefix: Option<&str>,
    manifest: &DeploymentManifest,
) -> Vec<(Option<String>, Option<String>)> {
    listing_segments_after(list_prefix, manifest, None)
}

/// Splits the planning listing into `(start_after, inclusive_upper_bound)` key ranges at
/// evenly spaced manifest keys after `initial_start_after`.
fn listing_segments_after(
    list_prefix: Option<&str>,
    manifest: &DeploymentManifest,
    initial_start_after: Option<&str>,
) -> Vec<(Option<String>, Option<String>)> {
    let prefix = list_prefix.unwrap_or("");
    let remaining_keys: Vec<String> = manifest
        .keys()
        .map(|relative_key| format!("{prefix}{relative_key}"))
        .filter(|full_key| initial_start_after.is_none_or(|after| full_key.as_str() > after))
        .collect();
    let total = remaining_keys.len();
    let segments = (total / LISTING_SEGMENT_MANIFEST_KEYS).clamp(1, MAX_LISTING_SEGMENTS);
    let mut boundaries = if segments > 1 {
        remaining_keys
            .iter()
            .enumerate()
            .filter(|(index, _)| *index > 0 && (index * segments) % total < segments)
            .map(|(_, full_key)| full_key.clone())
            .take(segments - 1)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    boundaries.dedup();

    let mut ranges = Vec::with_capacity(boundaries.len() + 1);
    let mut start_after = initial_start_after.map(ToOwned::to_owned);
    for boundary in boundaries {
        ranges.push((start_after, Some(boundary.clone())));
        start_after = Some(boundary);
    }
    ranges.push((start_after, None));
    ranges
}

pub(super) async fn delete_stale_objects(
    state: &AppState,
    context: StaleCleanupContext<'_>,
) -> Result<()> {
    let StaleCleanupContext {
        request,
        protected_prefix,
        previous_cleanup_prefix,
        filters,
        manifest,
        destination_plan,
        preloaded_owner_tags,
        stats,
        work_deadline,
    } = context;
    let delete_current_stale = request.delete_stale_objects_on_deployment
        && destination_plan.current_stale.has_candidates();
    let delete_previous_stale =
        previous_cleanup_prefix.is_some() && destination_plan.previous_stale.has_candidates();

    // Reuse the bucket ownership tags already fetched concurrently during planning when
    // available, avoiding an extra sequential GetBucketTagging round trip.
    let owner_tags = if delete_current_stale || delete_previous_stale {
        match preloaded_owner_tags {
            Some(result) => Some(result?),
            None => Some(read_bucket_owner_tags(state, &request.dest_bucket_name).await?),
        }
    } else {
        None
    };

    let current_cleanup_authorized = match owner_tags.as_ref().filter(|_| delete_current_stale) {
        Some(tags)
            if tags.has_competing_owner(
                &request.dest_bucket_prefix,
                protected_prefix,
                &request.destination_owner_id,
            ) =>
        {
            warn!(
                "stale destination objects retained because another custom resource owns an overlapping namespace"
            );
            false
        }
        Some(_) => true,
        None => false,
    };
    let previous_cleanup_authorized = match previous_cleanup_prefix
        .filter(|_| delete_previous_stale)
        .zip(owner_tags.as_ref())
    {
        Some((prefix, tags))
            if tags.has_competing_owner(prefix, None, &request.destination_owner_id) =>
        {
            warn!(
                "previous destination retained because another custom resource owns an overlapping namespace"
            );
            false
        }
        Some(_) => true,
        None => false,
    };
    if !current_cleanup_authorized && !previous_cleanup_authorized {
        return Ok(());
    }

    // Timing is recorded inside `delete_stale_objects_with_retry`, which is the only
    // place that knows whether the two cleanup legs ran as separable deletes or as one
    // shared listing scan. A single window here attributed both legs to whichever
    // counter matched `current_cleanup_authorized`, so a prefix move that deleted from
    // both namespaces reported `oldPrefixDelete: 0`.
    let retry_coordinator = RetryCoordinator::new();
    let retry = &request.runtime.put_object_retry;
    let (_, timings) = delete_stale_objects_with_retry(
        state,
        request,
        protected_prefix,
        previous_cleanup_prefix,
        current_cleanup_authorized,
        previous_cleanup_authorized,
        filters,
        manifest,
        destination_plan,
        stats,
        retry,
        &retry_coordinator,
        work_deadline,
    )
    .await?;
    if let Some(elapsed) = timings.current {
        stats.add_delete_millis(crate::util::duration_ms(elapsed));
    }
    if let Some(elapsed) = timings.previous {
        stats.add_old_prefix_delete_millis(crate::util::duration_ms(elapsed));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn delete_stale_objects_with_retry(
    state: &AppState,
    request: &DeploymentRequest,
    protected_prefix: Option<&str>,
    previous_cleanup_prefix: Option<&str>,
    delete_current_stale: bool,
    delete_previous_stale: bool,
    filters: &Filters,
    manifest: &DeploymentManifest,
    destination_plan: &DestinationPlan,
    stats: &DeploymentStats,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
) -> Result<(u64, StaleDeletionTimings)> {
    let mut timings = StaleDeletionTimings::default();
    let list_prefix = namespace_list_prefix(&request.dest_bucket_prefix);
    let strip_prefix = list_prefix.as_deref().unwrap_or("");
    let protected_namespace = protected_prefix.and_then(namespace_list_prefix);
    let previous_namespace = previous_cleanup_prefix.and_then(namespace_list_prefix);

    let retained_current = delete_current_stale
        .then(|| destination_plan.current_stale.keys())
        .flatten();
    let retained_previous = delete_previous_stale
        .then(|| destination_plan.previous_stale.keys())
        .flatten();
    if (!delete_current_stale || retained_current.is_some())
        && (!delete_previous_stale || retained_previous.is_some())
    {
        // Each leg deletes its own retained key list, so the two spans are separable
        // and each is attributed to its own phase counter.
        let mut deleted = 0_u64;
        if let Some(keys) = retained_current {
            let started = std::time::Instant::now();
            deleted = deleted.saturating_add(
                delete_keys_optional_stats(
                    state,
                    &request.dest_bucket_name,
                    keys,
                    Some(stats),
                    retry,
                    retry_coordinator,
                    work_deadline,
                )
                .await?,
            );
            timings.current = Some(started.elapsed());
        }
        if let Some(keys) = retained_previous {
            let started = std::time::Instant::now();
            deleted = deleted.saturating_add(
                delete_keys_optional_stats(
                    state,
                    &request.dest_bucket_name,
                    keys,
                    Some(stats),
                    retry,
                    retry_coordinator,
                    work_deadline,
                )
                .await?,
            );
            timings.previous = Some(started.elapsed());
        }
        return Ok((deleted, timings));
    }

    // The fallback is one listing pass whose predicate evaluates both namespaces
    // together (`unplanned_cleanup_key`), so its cost is genuinely shared and cannot be
    // split between the legs. Attribute the whole scan to the leg that caused it, and
    // to current cleanup when both legs ran.
    let started = std::time::Instant::now();
    let deleted = delete_unplanned_objects(
        state,
        UnplannedDeletionContext {
            bucket: &request.dest_bucket_name,
            list_prefix: list_prefix.as_deref(),
            strip_prefix,
            protected_namespace: protected_namespace.as_deref(),
            filters: Some(filters),
            manifest,
            stats,
            delete_current_stale,
            previous_namespace: delete_previous_stale
                .then_some(previous_namespace.as_deref())
                .flatten(),
        },
        retry,
        retry_coordinator,
        work_deadline,
    )
    .await?;
    let elapsed = started.elapsed();
    if delete_current_stale {
        timings.current = Some(elapsed);
    } else {
        timings.previous = Some(elapsed);
    }
    Ok((deleted, timings))
}

async fn delete_unplanned_objects(
    state: &AppState,
    context: UnplannedDeletionContext<'_>,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
) -> Result<u64> {
    delete_listed_objects_with_coordinator(
        state,
        context.bucket,
        context.list_prefix,
        Some(context.stats),
        retry,
        retry_coordinator,
        work_deadline,
        |key| unplanned_cleanup_key(key, &context),
    )
    .await
}

fn unplanned_cleanup_key(key: &str, context: &UnplannedDeletionContext<'_>) -> bool {
    let current_stale = context.delete_current_stale
        && unplanned_destination_key(
            key,
            context.strip_prefix,
            context.protected_namespace,
            context.filters,
            context.manifest,
        );
    let previous_stale = context
        .previous_namespace
        .is_some_and(|prefix| key.starts_with(prefix))
        && unplanned_destination_key(key, context.strip_prefix, None, None, context.manifest);
    current_stale || previous_stale
}

async fn delete_listed_objects<F>(
    state: &AppState,
    bucket: &str,
    list_prefix: Option<&str>,
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    work_deadline: Instant,
    should_delete: F,
) -> Result<u64>
where
    F: Fn(&str) -> bool,
{
    let retry_coordinator = RetryCoordinator::new();
    delete_listed_objects_with_coordinator(
        state,
        bucket,
        list_prefix,
        stats,
        retry,
        &retry_coordinator,
        work_deadline,
        should_delete,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn delete_listed_objects_with_coordinator<F>(
    state: &AppState,
    bucket: &str,
    list_prefix: Option<&str>,
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
    should_delete: F,
) -> Result<u64>
where
    F: Fn(&str) -> bool,
{
    let mut pager = DestinationListPager::allow_missing_bucket(state, bucket, list_prefix);
    let mut response = match pager.next_page().await? {
        Some(response) => response,
        None => return Ok(0),
    };
    let mut deleted = 0_u64;

    loop {
        if let Some(stats) = stats {
            stats.record_destination_page_objects(response.contents.len() as u64);
        }
        let keys_to_delete = response
            .contents
            .iter()
            .filter_map(|object| object.key.as_deref())
            .filter(|key| should_delete(key))
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();

        if pager.has_more() {
            // The cursor is fixed by the current page, so listing the next page is
            // independent of deleting keys behind that cursor.
            let (next_page, deleted_page) = tokio::join!(
                pager.next_page(),
                delete_keys_optional_stats(
                    state,
                    bucket,
                    &keys_to_delete,
                    stats,
                    retry,
                    retry_coordinator,
                    work_deadline,
                ),
            );
            deleted = deleted.saturating_add(deleted_page?);
            match next_page? {
                Some(next) => response = next,
                None => return Ok(deleted),
            }
        } else {
            deleted = deleted.saturating_add(
                delete_keys_optional_stats(
                    state,
                    bucket,
                    &keys_to_delete,
                    stats,
                    retry,
                    retry_coordinator,
                    work_deadline,
                )
                .await?,
            );
            return Ok(deleted);
        }
    }
}

/// Drives one destination `ListObjectsV2` pagination loop.
///
/// Each `next_page` call issues exactly one list request whose cursor is the last
/// key of the previous page, and `has_more` reports whether the last returned page
/// was truncated (so the caller can fetch the next page concurrently with work on
/// the current one). The cursor and stop condition match the S3 `start-after`
/// pagination contract byte for byte, including the `IsTruncated` fallback and the
/// empty-page guard.
struct DestinationListPager<'a> {
    state: &'a AppState,
    bucket: &'a str,
    prefix: Option<&'a str>,
    start_after: Option<String>,
    /// Inclusive last key of a bounded listing range; keys after it belong to the next
    /// range and are dropped from the page that crosses it.
    upper_bound: Option<String>,
    finished: bool,
    missing_bucket_is_empty: bool,
}

pub(super) type ListPage = ListObjectsV2Output;

impl<'a> DestinationListPager<'a> {
    fn new(state: &'a AppState, bucket: &'a str, prefix: Option<&'a str>) -> Self {
        Self::segment(state, bucket, prefix, None, None)
    }

    /// Lists only the keys after `start_after` up to and including `upper_bound`.
    fn segment(
        state: &'a AppState,
        bucket: &'a str,
        prefix: Option<&'a str>,
        start_after: Option<String>,
        upper_bound: Option<String>,
    ) -> Self {
        Self {
            state,
            bucket,
            prefix,
            start_after,
            upper_bound,
            finished: false,
            missing_bucket_is_empty: false,
        }
    }

    fn into_pages(
        self,
    ) -> std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<ListPage>> + Send + 'a>> {
        Box::pin(futures_util::stream::try_unfold(
            self,
            |mut pager| async move { Ok(pager.next_page().await?.map(|page| (page, pager))) },
        ))
    }

    /// Cleanup-listing variant: a missing bucket makes the namespace empty by
    /// definition, so `next_page` returns `Ok(None)` instead of an error.
    fn allow_missing_bucket(state: &'a AppState, bucket: &'a str, prefix: Option<&'a str>) -> Self {
        Self {
            missing_bucket_is_empty: true,
            ..Self::new(state, bucket, prefix)
        }
    }

    /// Whether the last returned page was truncated and therefore has a successor.
    fn has_more(&self) -> bool {
        !self.finished
    }

    async fn next_page(&mut self) -> Result<Option<ListPage>> {
        if self.finished {
            return Ok(None);
        }
        let start_after = self.start_after.take();
        let response = self
            .state
            .destination_s3
            .list_objects_v2(self.bucket, self.prefix, start_after.as_deref(), true)
            .await;
        let mut response = match response {
            Ok(response) => response,
            Err(error)
                if self.missing_bucket_is_empty
                    && service_error_code(&error) == Some("NoSuchBucket") =>
            {
                warn!(
                    bucket = self.bucket,
                    "destination bucket does not exist during cleanup listing; treating the namespace as empty"
                );
                return Ok(None);
            }
            Err(error) => {
                let bucket = self.bucket;
                return Err(error).with_context(|| match self.prefix {
                    Some(prefix) => {
                        format!("failed to list destination bucket {bucket} with prefix {prefix}")
                    }
                    None => format!("failed to list destination bucket {bucket}"),
                });
            }
        };

        // Decode URL-encoded keys in place before any predicate or deletion sees them.
        let mut last_key = None;
        for object in &mut response.contents {
            if let Some(key) = object.key.take() {
                object.key = Some(decode_destination_key(key)?);
                last_key = object.key.as_deref();
            }
        }
        let last_key = last_key.map(ToOwned::to_owned);
        let mut reached_upper_bound = false;
        if let Some(upper_bound) = self.upper_bound.as_deref()
            && let Some(cut) = response
                .contents
                .iter()
                .position(|object| object.key.as_deref().is_some_and(|key| key > upper_bound))
        {
            response.contents.truncate(cut);
            reached_upper_bound = true;
        }
        if reached_upper_bound || !response.is_truncated || last_key.is_none() {
            self.finished = true;
        } else {
            self.start_after = last_key;
        }
        Ok(Some(response))
    }
}

/// Decode S3 form-style URL encoding once in the SDK string's allocation.
/// Raw `+` means space; percent-decoded `%2B` remains a literal plus.
/// Validate escapes during compaction without another scan or allocation.
fn decode_destination_key(key: String) -> Result<String> {
    let Some(first_escape) = key.find(['%', '+']) else {
        return Ok(key);
    };
    let mut bytes = key.into_bytes();
    let mut read = first_escape;
    let mut write = first_escape;
    while read < bytes.len() {
        let byte = if bytes[read] == b'%' {
            let hex = bytes
                .get(read + 1..read + 3)
                .and_then(|pair| Some((hex_digit(pair[0])?, hex_digit(pair[1])?)))
                .ok_or_else(|| {
                    anyhow!("invalid URL-encoded destination key: malformed percent escape")
                })?;
            read += 3;
            (hex.0 << 4) | hex.1
        } else {
            let byte = bytes[read];
            read += 1;
            if byte == b'+' { b' ' } else { byte }
        };
        bytes[write] = byte;
        write += 1;
    }
    bytes.truncate(write);
    String::from_utf8(bytes).context("invalid URL-encoded destination key: invalid UTF-8")
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

async fn delete_keys_optional_stats(
    state: &AppState,
    bucket: &str,
    keys: &[String],
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
) -> Result<u64> {
    if keys.is_empty() {
        return Ok(0);
    }

    // Partition keys containing characters forbidden in XML 1.0 (e.g. U+0000..=U+0008,
    // U+000B, U+000C, U+000E..=U+001F): `DeleteObjects` rejects them with MalformedXML,
    // while individual `DeleteObject` calls pass the key percent-encoded in the URL path.
    let (control_keys, xml_safe_keys): (Vec<&String>, Vec<&String>) = keys
        .iter()
        .partition(|key| contains_xml_1_0_illegal_control_char(key));

    let (single_keys, batched_keys) = if keys.len() <= SINGLE_DELETE_MAX_KEYS {
        (keys.iter().collect(), Vec::new())
    } else {
        (control_keys, xml_safe_keys)
    };

    let mut deleted = 0_u64;
    if !batched_keys.is_empty() {
        let owned_batches: Vec<Vec<String>> = batched_keys
            .chunks(DELETE_OBJECTS_BATCH_KEYS)
            .map(|chunk| chunk.iter().map(|key| (*key).clone()).collect())
            .collect();
        let mut chunks = futures_util::stream::iter(owned_batches)
            .map(|chunk| async move {
                delete_key_chunk(
                    state,
                    bucket,
                    &chunk,
                    stats,
                    retry,
                    retry_coordinator,
                    work_deadline,
                )
                .await
            })
            .buffer_unordered(DELETE_OBJECTS_CONCURRENCY);
        while let Some(result) = chunks.next().await {
            let (chunk_deleted, bucket_missing) = result?;
            deleted = deleted.saturating_add(chunk_deleted);
            if bucket_missing {
                return Ok(deleted);
            }
        }
    }

    if !single_keys.is_empty() {
        let mut single_deletes = futures_util::stream::iter(single_keys)
            .map(|key| {
                delete_single_key(
                    state,
                    bucket,
                    key.as_str(),
                    stats,
                    retry,
                    retry_coordinator,
                    work_deadline,
                )
            })
            .buffer_unordered(SINGLE_DELETE_CONCURRENCY);
        while let Some(result) = single_deletes.next().await {
            let (single_deleted, bucket_missing) = result?;
            deleted = deleted.saturating_add(single_deleted);
            if bucket_missing {
                return Ok(deleted);
            }
        }
    }

    Ok(deleted)
}

#[allow(clippy::too_many_arguments)]
async fn delete_single_key(
    state: &AppState,
    bucket: &str,
    key: &str,
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
) -> Result<(u64, bool)> {
    let max_attempts = retry.max_attempts.max(1);
    for attempt in 1..=max_attempts {
        if !retry_coordinator
            .wait_for_throttle_cooldown_before_deadline(
                &DeleteRetryDiagnostics { stats },
                work_deadline,
            )
            .await
        {
            return Err(anyhow!(
                "destination DeleteObject throttle cooldown reaches or exceeds the deployment work deadline"
            ));
        }
        if let Some(stats) = stats {
            stats.record_delete_sdk_call(1);
        }
        match state.destination_s3.delete_object(bucket, key, None).await {
            Ok(()) => {
                if let Some(stats) = stats {
                    stats.record_delete_response(1, 0);
                }
                return Ok((1, false));
            }
            Err(error) if service_error_code(&error) == Some("NoSuchBucket") => {
                warn!(
                    bucket,
                    "destination bucket does not exist during cleanup deletion; treating the requested object as deleted"
                );
                if let Some(stats) = stats {
                    stats.record_delete_no_such_bucket(1);
                }
                return Ok((0, true));
            }
            Err(error) => {
                if let Some(stats) = stats {
                    stats.record_delete_failure(1);
                }
                let throttled =
                    service_error_code(&error).is_some_and(crate::util::is_throttle_error_code);
                if is_retryable_delete_error(&error) && attempt < max_attempts {
                    if !wait_for_delete_retry_before_deadline(
                        retry_coordinator,
                        retry,
                        attempt,
                        throttled,
                        work_deadline,
                        stats,
                    )
                    .await
                    {
                        return Err(error).with_context(|| {
                            "not retrying destination DeleteObject because its retry wait reaches or exceeds the deployment work deadline"
                        });
                    }
                    continue;
                }
                return Err(error)
                    .with_context(|| format!("failed to delete object from bucket {bucket}"));
            }
        }
    }
    Err(anyhow!("failed to delete object from bucket {bucket}"))
}

#[allow(clippy::too_many_arguments)]
async fn delete_key_chunk(
    state: &AppState,
    bucket: &str,
    keys: &[String],
    stats: Option<&DeploymentStats>,
    retry: &PutObjectRetryOptions,
    retry_coordinator: &RetryCoordinator,
    work_deadline: Instant,
) -> Result<(u64, bool)> {
    let mut pending = keys.iter().map(String::as_str).collect::<Vec<_>>();
    let mut deleted = 0_u64;
    let max_attempts = retry.max_attempts.max(1);

    for attempt in 1..=max_attempts {
        if !retry_coordinator
            .wait_for_throttle_cooldown_before_deadline(
                &DeleteRetryDiagnostics { stats },
                work_deadline,
            )
            .await
        {
            return Err(anyhow!(
                "destination DeleteObjects throttle cooldown reaches or exceeds the deployment work deadline"
            ));
        }

        let requested = pending.len();
        if let Some(stats) = stats {
            stats.record_delete_sdk_call(requested as u64);
        }
        let objects: Vec<DeleteObjectTarget<'_>> = pending
            .iter()
            .map(|key| DeleteObjectTarget { key, etag: None })
            .collect();

        let response = state.destination_s3.delete_objects(bucket, &objects).await;

        match response {
            Ok(response) => {
                let (inferred_deleted, unconfirmed) =
                    inferred_delete_counts(requested as u64, response.errors.len() as u64);
                if let Some(stats) = stats {
                    stats.record_delete_response(inferred_deleted, unconfirmed);
                }
                deleted = deleted.saturating_add(inferred_deleted);
                if response.errors.is_empty() {
                    return Ok((deleted, false));
                }

                let retryable = response.errors.iter().all(|error| {
                    error
                        .code
                        .as_deref()
                        .is_some_and(is_retryable_delete_service_code)
                        && error.key.is_some()
                });
                let throttled = response.errors.iter().any(|error| {
                    error
                        .code
                        .as_deref()
                        .is_some_and(crate::util::is_throttle_error_code)
                });
                if retryable && attempt < max_attempts {
                    if !wait_for_delete_retry_before_deadline(
                        retry_coordinator,
                        retry,
                        attempt,
                        throttled,
                        work_deadline,
                        stats,
                    )
                    .await
                    {
                        return Err(partial_delete_error(bucket, &response.errors)).context(
                            "not retrying destination DeleteObjects because its retry wait reaches or exceeds the deployment work deadline",
                        );
                    }
                    let failed_keys = response
                        .errors
                        .iter()
                        .filter_map(|error| error.key.as_deref())
                        .collect::<HashSet<_>>();
                    pending.retain(|key| failed_keys.contains(*key));
                    warn!(
                        attempt,
                        max_attempts,
                        remaining_objects = pending.len(),
                        "destination DeleteObjects response contained retryable object errors; retrying"
                    );
                    continue;
                }
                return Err(partial_delete_error(bucket, &response.errors));
            }
            Err(error) if service_error_code(&error) == Some("NoSuchBucket") => {
                warn!(
                    bucket,
                    "destination bucket does not exist during cleanup deletion; treating the requested objects as deleted"
                );
                if let Some(stats) = stats {
                    stats.record_delete_no_such_bucket(requested as u64);
                }
                return Ok((deleted, true));
            }
            Err(error) => {
                if let Some(stats) = stats {
                    stats.record_delete_failure(requested as u64);
                }
                let throttled =
                    service_error_code(&error).is_some_and(crate::util::is_throttle_error_code);
                if is_retryable_delete_error(&error) && attempt < max_attempts {
                    if !wait_for_delete_retry_before_deadline(
                        retry_coordinator,
                        retry,
                        attempt,
                        throttled,
                        work_deadline,
                        stats,
                    )
                    .await
                    {
                        return Err(error).with_context(|| {
                            "not retrying destination DeleteObjects because its retry wait reaches or exceeds the deployment work deadline"
                        });
                    }
                    warn!(
                        attempt,
                        max_attempts,
                        error_code = ?service_error_code(&error),
                        "destination DeleteObjects attempt failed; retrying"
                    );
                    continue;
                }
                return Err(error)
                    .with_context(|| format!("failed to delete objects from bucket {bucket}"));
            }
        }
    }

    Err(anyhow!("failed to delete objects from bucket {bucket}"))
}

fn partial_delete_error(bucket: &str, errors: &[DeleteErrorEntry]) -> anyhow::Error {
    let details = errors
        .iter()
        .map(|error| {
            let key = error.key.as_deref().unwrap_or("<unknown-key>");
            let code = error.code.as_deref().unwrap_or("<unknown-code>");
            let message = error.message.as_deref().unwrap_or("<no-message>");
            format!("{key}: {code} ({message})")
        })
        .collect::<Vec<_>>()
        .join(", ");
    anyhow!("failed to delete some objects from bucket {bucket}: {details}")
}

fn is_retryable_delete_service_code(code: &str) -> bool {
    crate::util::is_throttle_error_code(code)
        || matches!(
            code,
            "InternalError" | "RequestTimeout" | "RequestTimeoutException" | "ServiceUnavailable"
        )
}

fn is_retryable_delete_error(error: &AwsError) -> bool {
    match error {
        AwsError::ServiceError { status, code, .. } => {
            is_retryable_http_status(*status)
                || code
                    .as_deref()
                    .is_some_and(is_retryable_delete_service_code)
        }
        AwsError::TimeoutError(_) | AwsError::DispatchFailure { .. } => true,
        AwsError::ResponseError { status, .. } => is_retryable_http_status(*status),
        AwsError::ConstructionFailure(_) => false,
    }
}

struct DeleteRetryDiagnostics<'a> {
    stats: Option<&'a DeploymentStats>,
}

impl RetryDiagnostics for DeleteRetryDiagnostics<'_> {
    fn record_retry(&self, throttled: bool) {
        if let Some(stats) = self.stats {
            stats.record_delete_retry(throttled);
        }
    }

    fn record_throttle_retry_wait(&self, elapsed: Duration) {
        if let Some(stats) = self.stats {
            stats.record_delete_throttle_cooldown_wait(crate::util::duration_ms(elapsed));
        }
    }

    fn record_retry_wait(&self, _delay: Duration) {
        // Delete diagnostics do not expose non-throttled retry wait time.
    }

    fn record_throttle_cooldown_sleep(&self, _delay: Duration) {
        // Delete diagnostics retain one aggregate cooldown observation per retry.
    }
}

async fn wait_for_delete_retry_before_deadline(
    coordinator: &RetryCoordinator,
    retry: &PutObjectRetryOptions,
    attempt: usize,
    throttled: bool,
    work_deadline: Instant,
    stats: Option<&DeploymentStats>,
) -> bool {
    coordinator
        .wait_for_retry_before_deadline(
            &DeleteRetryDiagnostics { stats },
            retry,
            attempt,
            throttled,
            work_deadline,
        )
        .await
}

fn inferred_delete_counts(requested: u64, service_errors: u64) -> (u64, u64) {
    let unconfirmed = service_errors.min(requested);
    (requested - unconfirmed, unconfirmed)
}

pub(super) fn destination_etag_matches(
    destination_objects: &HashMap<String, DestinationObject>,
    relative_key: &str,
    expected_etag: &str,
) -> bool {
    destination_objects
        .get(relative_key)
        .and_then(|object| object.etag.as_deref())
        == Some(expected_etag)
}

pub(super) fn destination_md5_and_size_match(
    object: &DestinationObject,
    expected_md5: &str,
    expected_size: u64,
) -> bool {
    object.size == Some(expected_size) && object.etag.as_deref() == Some(expected_md5)
}

pub(super) fn destination_write_precondition(
    object: Option<&DestinationObject>,
) -> Option<DestinationWritePrecondition> {
    match object {
        None => Some(DestinationWritePrecondition::IfNoneMatch),
        Some(object) => object
            .etag
            .as_deref()
            .map(|etag| DestinationWritePrecondition::IfMatch(format!("\"{etag}\""))),
    }
}

pub(super) fn normalize_etag(etag: &str) -> Option<String> {
    let normalized = etag.trim().trim_matches('"').to_ascii_lowercase();
    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

fn service_error_code(error: &AwsError) -> Option<&str> {
    error.service_code()
}

/// Records one listed destination object and reports whether it is a stale candidate
/// for the current namespace. `relative_key` must be the caller-computed
/// `strip_destination_prefix(strip_prefix, key)`: sharing one strip and one manifest
/// lookup between this function and the caller's previous-namespace predicate avoids
/// a second per-key allocation and BTreeMap lookup on destination moves.
///
/// A key whose relative form is empty is the namespace root itself (for example the
/// object `site/` under the `site/` prefix). It is deliberately excluded from both
/// the metadata map and the stale-candidate predicate: no archive entry can produce
/// an empty relative key, so it can never be part of the manifest. The deliberate
/// consequence is that a zero-byte folder-marker object at the exact namespace root
/// is immortal across Create/Update stale cleanup — it is only removed by Delete
/// lifecycle cleanup, which deletes every key under the namespace including the root
/// key itself. This is a documented limitation, not a bug: treating the root marker
/// as stale would risk deleting a key that an external writer owns.
fn record_destination_object(
    key: &str,
    relative_key: &str,
    etag: Option<&str>,
    size: Option<u64>,
    context: DestinationRecordContext<'_>,
    objects: &mut HashMap<String, DestinationObject>,
) -> bool {
    if relative_key.is_empty() {
        return false;
    }
    if !context.manifest.contains_key(relative_key) {
        return context.detect_stale_candidates
            && !key_is_excluded(key, context.protected_namespace)
            && context.filters.should_include(relative_key);
    }

    objects.insert(
        relative_key.to_owned(),
        DestinationObject {
            etag: etag.and_then(normalize_etag),
            size,
        },
    );
    false
}

#[cfg(test)]
fn stale_destination_key(
    key: &str,
    strip_prefix: &str,
    filters: &Filters,
    manifest: &DeploymentManifest,
) -> bool {
    unplanned_destination_key(key, strip_prefix, None, Some(filters), manifest)
}

/// The pre-fusion form of `record_destination_object`: strips `strip_prefix` from
/// `key` internally. Kept under `#[cfg(test)]` as the reference behavior the fused
/// planning loop must match.
#[cfg(test)]
fn record_destination_object_original(
    key: &str,
    strip_prefix: &str,
    etag: Option<&str>,
    size: Option<u64>,
    context: DestinationRecordContext<'_>,
    objects: &mut HashMap<String, DestinationObject>,
) -> bool {
    let relative_key = strip_destination_prefix(strip_prefix, key);
    if relative_key.is_empty() {
        return false;
    }
    if !context.manifest.contains_key(relative_key) {
        return context.detect_stale_candidates
            && !key_is_excluded(key, context.protected_namespace)
            && context.filters.should_include(relative_key);
    }

    objects.insert(
        relative_key.to_owned(),
        DestinationObject {
            etag: etag.and_then(normalize_etag),
            size,
        },
    );
    false
}

fn unplanned_destination_key(
    key: &str,
    strip_prefix: &str,
    protected_namespace: Option<&str>,
    filters: Option<&Filters>,
    manifest: &DeploymentManifest,
) -> bool {
    let relative_key = strip_destination_prefix(strip_prefix, key);
    !relative_key.is_empty()
        && !key_is_excluded(key, protected_namespace)
        && !manifest.contains_key(relative_key)
        && filters.is_none_or(|filters| filters.should_include(relative_key))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use http::{Request, Response};
    use tracing_subscriber::fmt::MakeWriter;
    use tracing_subscriber::layer::SubscriberExt;

    use crate::aws::{HttpBody, HttpClient, RecordedRequest, ReplayEvent, StaticReplayClient};

    use super::{
        DeletionCandidates, DestinationObject, DestinationPlan, DestinationRecordContext,
        GuardedDeleteContext, GuardedDeleteOutcome, RetryCoordinator, UnplannedDeletionContext,
        delete_key_chunk, delete_listed_objects, guarded_delete_namespace, inferred_delete_counts,
        normalize_etag, record_destination_object, record_destination_object_original,
        stale_destination_key, unplanned_cleanup_key, unplanned_destination_key,
    };
    use crate::deployment::{
        DeploymentManifest, DeploymentRequest, Filters, PlannedAction, PlannedObject,
        PutObjectRetryJitter, PutObjectRetryOptions,
    };
    use crate::diagnostics::DeploymentStats;
    use crate::request::{compile_filters, strip_destination_prefix};
    use crate::state::AppState;

    #[test]
    fn listing_decoder_reuses_the_sdk_string_and_never_decodes_twice() {
        for (encoded, expected) in [
            ("site/plain.txt", "site/plain.txt"),
            ("site/a+b.txt", "site/a b.txt"),
            ("site/a%2Bb.txt", "site/a+b.txt"),
            ("site/+%2B%252B+.txt", "site/ +%2B .txt"),
            ("site/a%252Fb.txt", "site/a%2Fb.txt"),
            ("site/%25GG%2b%00", "site/%GG+\0"),
        ] {
            let key = encoded.to_string();
            let allocation = key.as_ptr();
            let decoded = super::decode_destination_key(key).unwrap();
            assert_eq!(decoded, expected);
            assert_eq!(decoded.as_ptr(), allocation);
        }
    }

    proptest::proptest! {
        #[test]
        fn listing_decoder_round_trips_utf8_keys(key in proptest::prelude::any::<String>()) {
            let encoded = urlencoding::encode(&key).replace("%20", "+");
            proptest::prop_assert_eq!(super::decode_destination_key(encoded).unwrap(), key);
        }
    }

    // Pin the SDK boundary: it preserves valid unencoded keys, rejects literal
    // XML-incompatible controls, and leaves explicitly URL-encoded keys encoded.
    #[tokio::test]
    async fn sdk_listing_preserves_xml_keys_but_requires_explicit_url_decoding() {
        for (wire_key, original) in [
            ("site/a\rb.txt", "site/a\rb.txt"),
            ("site/a&#x1;b.txt", "site/a\u{1}b.txt"),
            ("site/a%2Fb.txt", "site/a%2Fb.txt"),
            ("site/a+b.txt", "site/a+b.txt"),
            ("site/日本語.txt", "site/日本語.txt"),
            ("site/a&amp;&lt;&gt;&quot;&apos;.txt", "site/a&<>\"'.txt"),
        ] {
            let replay = StaticReplayClient::new(vec![list_page_event(wire_key, false)]);
            let state = replay_app_state(replay.clone());
            let page = state
                .destination_s3
                .list_objects_v2("destination", None, None, false)
                .await
                .unwrap();
            assert_eq!(page.contents[0].key.as_deref(), Some(original));
            assert!(
                !replay
                    .actual_requests()
                    .next()
                    .unwrap()
                    .uri()
                    .contains("encoding-type")
            );
        }
        let replay = StaticReplayClient::new(vec![list_page_event("site/a\u{1}b.txt", false)]);
        let state = replay_app_state(replay.clone());
        state
            .destination_s3
            .list_objects_v2("destination", None, None, false)
            .await
            .expect_err("literal XML control must fail parsing");
        assert_eq!(replay.actual_requests().count(), 1);

        let encoded = "site/a%252Fb%2B%0D%01.txt";
        let replay = StaticReplayClient::new(vec![encoded_list_page_event(&[encoded], false)]);
        let state = replay_app_state(replay);
        let page = state
            .destination_s3
            .list_objects_v2("destination", None, None, true)
            .await
            .unwrap();
        assert_eq!(page.contents[0].key.as_deref(), Some(encoded));
    }

    #[tokio::test]
    async fn listing_decodes_exact_keys_and_start_after_once() {
        let first = [
            "site/a%0Db.txt",
            "site/a%0Ab.txt",
            "site/a%01b.txt",
            "site/a%252Fb.txt",
            "site/plus+sign.txt",
        ];
        let second = [
            "site/plus%2Bsign.txt",
            "site/%E6%97%A5%E6%9C%AC%E8%AA%9E.txt",
            "site/a%26%3C%3E%22%27.txt",
        ];
        let replay = StaticReplayClient::new(vec![
            encoded_list_page_event(&first, true),
            encoded_list_page_event(&second, false),
        ]);
        let state = replay_app_state(replay.clone());
        let mut pager = super::DestinationListPager::new(&state, "destination", Some("site/"));
        let first = pager.next_page().await.unwrap().unwrap();
        assert_eq!(
            first
                .contents
                .iter()
                .filter_map(|object| object.key.as_deref())
                .collect::<Vec<_>>(),
            [
                "site/a\rb.txt",
                "site/a\nb.txt",
                "site/a\u{1}b.txt",
                "site/a%2Fb.txt",
                "site/plus sign.txt"
            ]
        );
        let second = pager.next_page().await.unwrap().unwrap();
        assert_eq!(
            second
                .contents
                .iter()
                .filter_map(|object| object.key.as_deref())
                .collect::<Vec<_>>(),
            ["site/plus+sign.txt", "site/日本語.txt", "site/a&<>\"'.txt"]
        );
        assert!(pager.next_page().await.unwrap().is_none());
        let requests = replay.actual_requests().collect::<Vec<_>>();
        assert_eq!(requests.len(), 2);
        assert!(
            requests
                .iter()
                .all(|request| request.uri().contains("encoding-type=url"))
        );
        assert!(
            requests[1]
                .uri()
                .contains("start-after=site%2Fplus%20sign.txt")
        );
        assert!(!requests[1].uri().contains("continuation-token"));
    }

    #[tokio::test]
    async fn listing_cursor_serializes_each_decoded_spelling_exactly_once() {
        for (encoded, query) in [
            ("site/plus+sign.txt", "site%2Fplus%20sign.txt"),
            ("site/plus%2Bsign.txt", "site%2Fplus%2Bsign.txt"),
            ("site/a%252Fb.txt", "site%2Fa%252Fb.txt"),
        ] {
            let replay = StaticReplayClient::new(vec![
                encoded_list_page_event(&[encoded], true),
                encoded_list_page_event(&[], false),
            ]);
            let state = replay_app_state(replay.clone());
            let mut pager = super::DestinationListPager::new(&state, "destination", Some("site/"));
            pager.next_page().await.unwrap();
            pager.next_page().await.unwrap();
            assert!(
                replay
                    .actual_requests()
                    .nth(1)
                    .unwrap()
                    .uri()
                    .contains(&format!("start-after={query}"))
            );
        }
    }

    #[tokio::test]
    async fn listed_keys_keep_filters_manifest_and_retained_or_relisted_deletion_exact() {
        let keys = [
            "site%2B%25/a%252Fb.txt",
            "site%2B%25/a%2Fb.txt",
            "site%2B%25/cr%0D.txt",
            "site%2B%25/skip%01.txt",
            "site%2B%25/plus%2B.txt",
            "site%2B%25/plus+.txt",
            "site%2B%25/lf%0A.txt",
            "site%2B%25/%E6%97%A5%E6%9C%AC%E8%AA%9E.txt",
            "site%2B%25/xml%26%3C%3E%22%27.txt",
        ];
        for overflow in [false, true] {
            let mut events = vec![encoded_list_page_event(&keys, false)];
            if overflow {
                events.push(encoded_list_page_event(&keys, false));
            }
            events.extend((0..7).map(|_| delete_success_event()));
            let replay = StaticReplayClient::new(events);
            let state = replay_app_state(replay.clone());
            let mut request = DeploymentRequest::for_test();
            request.dest_bucket_prefix = "site+%".to_string();
            let stats = DeploymentStats::default();
            let filters = compile_filters(&["skip*".to_string()], &[]).unwrap();
            let mut manifest = DeploymentManifest::new();
            manifest.insert(
                "a%2Fb.txt".to_string(),
                PlannedObject {
                    relative_key: "a%2Fb.txt".to_string(),
                    expected_etag: None,
                    action: PlannedAction::CopyObject {
                        source_index: 0,
                        size: Some(1),
                    },
                },
            );
            let mut plan =
                super::plan_destination(&state, &request, None, None, &filters, &manifest, &stats)
                    .await
                    .unwrap();
            assert_eq!(plan.objects.len(), 1);
            assert_eq!(plan.objects.get("a%2Fb.txt").unwrap().size, Some(1));
            assert_eq!(
                plan.current_stale.keys().unwrap(),
                [
                    "site+%/a/b.txt",
                    "site+%/cr\r.txt",
                    "site+%/plus+.txt",
                    "site+%/plus .txt",
                    "site+%/lf\n.txt",
                    "site+%/日本語.txt",
                    "site+%/xml&<>\"'.txt"
                ]
            );
            if overflow {
                plan.current_stale = DeletionCandidates::Overflow;
            }
            let (deleted, _) = super::delete_stale_objects_with_retry(
                &state,
                &request,
                None,
                None,
                true,
                false,
                &filters,
                &manifest,
                &plan,
                &stats,
                &retry_options(1, 0),
                &RetryCoordinator::new(),
                tokio::time::Instant::now() + Duration::from_secs(10),
            )
            .await
            .unwrap();
            assert_eq!(deleted, 7);
            let requests = replay.actual_requests().collect::<Vec<_>>();
            assert_eq!(
                requests
                    .iter()
                    .filter(|request| request.method() == "GET")
                    .count(),
                if overflow { 2 } else { 1 }
            );
            let mut deleted_paths = requests
                .iter()
                .filter(|request| request.method() == "DELETE")
                .map(|request| {
                    let uri = request.uri();
                    let (_, path) = uri.split_once("/destination/").unwrap();
                    path.to_string()
                })
                .collect::<Vec<_>>();
            deleted_paths.sort_unstable();
            assert_eq!(
                deleted_paths,
                [
                    "site%2B%25/%E6%97%A5%E6%9C%AC%E8%AA%9E.txt",
                    "site%2B%25/a/b.txt",
                    "site%2B%25/cr%0D.txt",
                    "site%2B%25/lf%0A.txt",
                    "site%2B%25/plus%20.txt",
                    "site%2B%25/plus%2B.txt",
                    "site%2B%25/xml%26%3C%3E%22%27.txt",
                ]
            );
        }
    }

    #[tokio::test]
    async fn malformed_listing_fails_before_predicates_or_deleting_any_key_on_that_page() {
        for malformed in [
            "site/bad%",
            "site/bad%2",
            "site/bad%GG",
            "site/bad%0G",
            "site/bad%FF",
            "site/bad%C3%28",
        ] {
            let replay = StaticReplayClient::new(vec![encoded_list_page_event(
                &["site/valid.txt", malformed],
                false,
            )]);
            let state = replay_app_state(replay.clone());
            let error = delete_listed_objects(
                &state,
                "destination",
                Some("site/"),
                None,
                &retry_options(3, 0),
                tokio::time::Instant::now() + Duration::from_secs(10),
                |_| panic!("a malformed page must not reach predicates"),
            )
            .await
            .expect_err("malformed encoding must fail");
            assert!(format!("{error:#}").contains("invalid URL-encoded destination key"));
            assert_eq!(replay.actual_requests().count(), 1);
        }
        let replay = StaticReplayClient::new(vec![replay_event(
            200,
            "<ListBucketResult><EncodingType>url</EncodingType><Contents><Key>site/valid.txt</Key></Contents><Contents><Key>site/bad\u{1}.txt</Key></Contents></ListBucketResult>",
        )]);
        let state = replay_app_state(replay.clone());
        delete_listed_objects(
            &state,
            "destination",
            Some("site/"),
            None,
            &retry_options(3, 0),
            tokio::time::Instant::now() + Duration::from_secs(10),
            |_| panic!("invalid XML must not reach predicates"),
        )
        .await
        .expect_err("invalid XML must fail");
        assert_eq!(replay.actual_requests().count(), 1);
    }

    #[test]
    fn fused_per_key_checks_match_the_original_two_predicate_path() {
        // The planning loop shares one strip and one manifest lookup between the
        // current-namespace stale predicate and the previous-namespace predicate.
        // Prove the fused form decides identically to calling the standalone
        // functions for every key shape the listing can produce.
        let filters = compile_filters(&["*.map".to_string()], &[]).unwrap();
        let mut manifest = DeploymentManifest::new();
        for relative_key in ["keep.txt", "dir/current.txt", "old/keep.txt"] {
            manifest.insert(
                relative_key.to_string(),
                PlannedObject {
                    relative_key: relative_key.to_string(),
                    expected_etag: None,
                    action: PlannedAction::CopyObject {
                        source_index: 0,
                        size: None,
                    },
                },
            );
        }
        let keys = [
            "site/keep.txt",        // in manifest: recorded, not stale
            "site/dir/current.txt", // in manifest: recorded, not stale
            "site/old.txt",         // stale in the current namespace
            "site/old/debug.map",   // stale, but excluded by the filter
            "site/",                // empty relative key: ignored
            "site/old/index.html",  // previous namespace, not in manifest
            "site/old/keep.txt",    // previous namespace, but in the manifest
        ];
        let previous_namespace = Some("site/old/");
        let context = |detect| DestinationRecordContext {
            protected_namespace: None,
            filters: &filters,
            manifest: &manifest,
            detect_stale_candidates: detect,
        };

        for detect in [false, true] {
            for key in keys {
                let mut fused_objects = HashMap::<String, DestinationObject>::new();
                let mut original_objects = HashMap::<String, DestinationObject>::new();
                let mut fused_current = DeletionCandidates::default();
                let mut fused_previous = DeletionCandidates::default();
                let mut original_current = DeletionCandidates::default();
                let mut original_previous = DeletionCandidates::default();

                // Fused form: what the planning loop does today.
                let relative_key = strip_destination_prefix("site/", key);
                if record_destination_object(
                    key,
                    relative_key,
                    Some("\"etag\""),
                    Some(1),
                    context(detect),
                    &mut fused_objects,
                ) {
                    fused_current.retain(key);
                }
                if !relative_key.is_empty()
                    && previous_namespace.is_some_and(|prefix| key.starts_with(prefix))
                    && !manifest.contains_key(relative_key)
                {
                    fused_previous.retain(key);
                }

                // Original form: the two standalone predicates the fusion replaced.
                if record_destination_object_original(
                    key,
                    "site/",
                    Some("\"etag\""),
                    Some(1),
                    context(detect),
                    &mut original_objects,
                ) {
                    original_current.retain(key);
                }
                if previous_namespace.is_some_and(|prefix| key.starts_with(prefix))
                    && unplanned_destination_key(key, "site/", None, None, &manifest)
                {
                    original_previous.retain(key);
                }

                assert_eq!(
                    fused_objects, original_objects,
                    "objects map diverges for {key:?} with detect={detect}"
                );
                assert_eq!(
                    fused_current.keys(),
                    original_current.keys(),
                    "current-stale candidates diverge for {key:?} with detect={detect}"
                );
                assert_eq!(
                    fused_current.has_candidates(),
                    original_current.has_candidates(),
                    "current-stale presence diverges for {key:?} with detect={detect}"
                );
                assert_eq!(
                    fused_previous.keys(),
                    original_previous.keys(),
                    "previous-stale candidates diverge for {key:?} with detect={detect}"
                );
                assert_eq!(
                    fused_previous.has_candidates(),
                    original_previous.has_candidates(),
                    "previous-stale presence diverges for {key:?} with detect={detect}"
                );
            }
        }
    }

    #[test]
    fn per_key_stale_detection_stays_cheap() {
        // Isolation guard for the per-key retention path added by P-6 (PR #90): the
        // planning loop must stay O(1)-ish per listed key. Comparing the detect-on
        // path against the detect-off baseline on the same thread keeps the guard
        // independent of machine speed and CI load; on a host build the P-6 retention
        // path measures ~1.0-1.3x the baseline, and a per-key pass that became
        // per-manifest (e.g. a full scan inside the loop) exceeds 25x.
        use std::time::Instant;

        let filters = compile_filters(&[], &[]).unwrap();
        let manifest: DeploymentManifest = (0..397)
            .map(|i| {
                let relative_key = format!("dir{:02}/asset{:04}.html", i / 20, i);
                (
                    relative_key,
                    PlannedObject {
                        relative_key: String::new(),
                        expected_etag: None,
                        action: PlannedAction::CopyObject {
                            source_index: 0,
                            size: None,
                        },
                    },
                )
            })
            .collect();
        let keys: Vec<String> = (0..442)
            .map(|i| format!("site/dir{:02}/asset{:04}.html", i / 20, i))
            .collect();
        let iterations = 500_u32;

        let measure = |detect: bool| -> std::time::Duration {
            let mut objects = HashMap::new();
            let mut candidates = DeletionCandidates::default();
            let started = Instant::now();
            for _ in 0..iterations {
                for key in &keys {
                    let relative_key = strip_destination_prefix("site/", key);
                    if record_destination_object(
                        key,
                        relative_key,
                        Some("\"abc\""),
                        Some(1),
                        DestinationRecordContext {
                            protected_namespace: None,
                            filters: &filters,
                            manifest: &manifest,
                            detect_stale_candidates: detect,
                        },
                        &mut objects,
                    ) {
                        candidates.retain(key);
                    }
                }
            }
            started.elapsed() / iterations
        };

        let baseline = measure(false);
        let detected = measure(true);
        assert!(
            detected < baseline * 25,
            "detect-on per-iteration cost {detected:?} is {:.1}x the baseline {baseline:?}; \
             stale detection must stay O(1)-ish per listed key",
            detected.as_secs_f64() / baseline.as_secs_f64(),
        );
    }

    #[test]
    fn delete_counts_are_inferred_from_requested_identifiers_without_errors() {
        assert_eq!(inferred_delete_counts(1_000, 0), (1_000, 0));
        assert_eq!(inferred_delete_counts(1_000, 3), (997, 3));
        assert_eq!(inferred_delete_counts(2, 4), (0, 2));
    }

    #[test]
    fn retained_deletion_candidates_fall_back_after_the_memory_cap() {
        let mut candidates = DeletionCandidates::default();
        let key = "x".repeat(1024);
        while candidates.keys().is_some() {
            candidates.retain(&key);
        }

        assert!(candidates.has_candidates());
        assert!(candidates.keys().is_none());
    }

    #[test]
    fn fused_cleanup_keeps_current_and_previous_authorization_scopes_separate() {
        let filters = compile_filters(&[], &[]).unwrap();
        let manifest = DeploymentManifest::new();
        let stats = crate::diagnostics::DeploymentStats::default();
        let current_only = UnplannedDeletionContext {
            bucket: "destination",
            list_prefix: Some("site/"),
            strip_prefix: "site/",
            protected_namespace: Some("site/initial/"),
            filters: Some(&filters),
            manifest: &manifest,
            stats: &stats,
            delete_current_stale: true,
            previous_namespace: None,
        };
        let previous_only = UnplannedDeletionContext {
            delete_current_stale: false,
            previous_namespace: Some("site/initial/"),
            ..current_only
        };

        assert!(!unplanned_cleanup_key(
            "site/initial/old.txt",
            &current_only
        ));
        assert!(unplanned_cleanup_key("site/other.txt", &current_only));
        assert!(unplanned_cleanup_key(
            "site/initial/old.txt",
            &previous_only
        ));
        assert!(!unplanned_cleanup_key("site/other.txt", &previous_only));
    }

    #[tokio::test]
    async fn guarded_delete_stops_after_a_competing_owner_is_found() {
        let replay =
            StaticReplayClient::new(vec![tagging_event("aws-cdk:cr-owned:site:other-owner")]);
        let state = replay_app_state(replay.clone());

        let outcome = guarded_delete_namespace(
            &state,
            GuardedDeleteContext {
                bucket: "destination",
                prefix: "site",
                excluded_prefix: None,
                current_owner_id: "current-owner",
                stats: None,
                retry: &retry_options(1, 0),
                work_deadline: tokio::time::Instant::now() + Duration::from_secs(10),
            },
        )
        .await
        .expect("ownership check should complete");

        assert_eq!(outcome, GuardedDeleteOutcome::Retained);
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["GET"]
        );
    }

    #[tokio::test]
    async fn guarded_delete_authorizes_before_listing_and_deleting() {
        let replay = StaticReplayClient::new(vec![
            tagging_event("aws-cdk:cr-owned:site:current-owner"),
            list_page_event("site/stale.txt", false),
            delete_success_event(),
        ]);
        let state = replay_app_state(replay.clone());

        let outcome = guarded_delete_namespace(
            &state,
            GuardedDeleteContext {
                bucket: "destination",
                prefix: "site",
                excluded_prefix: None,
                current_owner_id: "current-owner",
                stats: None,
                retry: &retry_options(1, 0),
                work_deadline: tokio::time::Instant::now() + Duration::from_secs(10),
            },
        )
        .await
        .expect("owned namespace should be deleted");

        assert!(matches!(
            outcome,
            GuardedDeleteOutcome::Deleted { objects: 1, .. }
        ));
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["GET", "GET", "DELETE"]
        );
    }

    #[tokio::test]
    async fn retained_candidates_delete_without_a_second_list() {
        let replay = StaticReplayClient::new(vec![delete_success_event()]);
        let state = replay_app_state(replay.clone());
        let retry = retry_options(1, 0);
        let coordinator = RetryCoordinator::new();
        let keys = vec!["site/stale.txt".to_string()];

        let deleted = super::delete_keys_optional_stats(
            &state,
            "destination",
            &keys,
            None,
            &retry,
            &coordinator,
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("retained planning candidates should delete directly");

        assert_eq!(deleted, 1);
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["DELETE"]
        );
    }

    #[tokio::test]
    async fn large_cleanups_batch_xml_safe_keys_and_delete_control_keys_alone() {
        let mut keys = (0..super::SINGLE_DELETE_MAX_KEYS)
            .map(|index| format!("site/k{index:04}&<>\"'\r\n.txt"))
            .collect::<Vec<_>>();
        keys.push("site/control\u{1}.txt".to_string());
        let batches = super::SINGLE_DELETE_MAX_KEYS / super::DELETE_OBJECTS_BATCH_KEYS;
        let replay =
            StaticReplayClient::new((0..=batches).map(|_| delete_success_event()).collect());
        let state = replay_app_state(replay.clone());

        let deleted = super::delete_keys_optional_stats(
            &state,
            "destination",
            &keys,
            None,
            &retry_options(1, 0),
            &RetryCoordinator::new(),
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("a large cleanup should delete every key");

        assert_eq!(deleted, keys.len() as u64);
        let requests = replay.actual_requests().collect::<Vec<_>>();
        let (single, batched): (Vec<_>, Vec<_>) = requests
            .iter()
            .partition(|request| request.method() == "DELETE");
        assert_eq!(batched.len(), batches);
        assert!(
            request_body(batched[0])
                .contains("<Key>site/k0000&amp;&lt;&gt;&quot;&apos;&#xD;&#xA;.txt</Key>")
        );
        assert_eq!(single.len(), 1);
        assert!(single[0].uri().ends_with("/site/control%01.txt"));
    }

    #[tokio::test]
    async fn both_cleanup_legs_are_timed_separately_when_each_deletes_its_own_keys() {
        // A same-bucket prefix move with `deletePreviousObjects` deletes from the
        // current namespace and the previous one. Both spans used to sit inside a
        // single window attributed to whichever counter matched the current-cleanup
        // flag, so the previous-namespace work reported `oldPrefixDelete: 0`.
        let replay = StaticReplayClient::new(vec![delete_success_event(), delete_success_event()]);
        let state = replay_app_state(replay.clone());
        let request = DeploymentRequest::for_test();
        let stats = DeploymentStats::default();
        let filters = Filters {
            exclude: Vec::new(),
            include: Vec::new(),
        };
        let manifest = DeploymentManifest::new();

        let mut current_stale = DeletionCandidates::default();
        current_stale.retain("site/current-stale.txt");
        let mut previous_stale = DeletionCandidates::default();
        previous_stale.retain("site/initial/previous-stale.txt");
        let plan = DestinationPlan {
            objects: HashMap::new(),
            current_stale,
            previous_stale,
        };

        let (deleted, timings) = super::delete_stale_objects_with_retry(
            &state,
            &request,
            None,
            Some("site/initial"),
            true,
            true,
            &filters,
            &manifest,
            &plan,
            &stats,
            &retry_options(1, 0),
            &RetryCoordinator::new(),
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("both retained key lists should delete");

        assert_eq!(deleted, 2);
        // Each leg deletes its own key list, so each is measured on its own. The
        // durations themselves are sub-millisecond against the replay client and would
        // both round to zero, so the assertion is on which legs were measured.
        assert!(
            timings.current.is_some(),
            "current-namespace deletion should be timed"
        );
        assert!(
            timings.previous.is_some(),
            "previous-namespace deletion should be timed, not folded into the current leg"
        );
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["DELETE", "DELETE"]
        );
    }

    #[tokio::test]
    async fn delete_objects_retries_a_transient_request_failure() {
        let replay = StaticReplayClient::new(vec![
            error_event(500, "InternalError"),
            delete_success_event(),
        ]);
        let state = replay_app_state(replay.clone());
        let retry = retry_options(2, 0);
        let coordinator = RetryCoordinator::new();
        let keys = vec!["site/a.txt".to_string(), "site/b.txt".to_string()];

        let deleted = delete_key_chunk(
            &state,
            "destination",
            &keys,
            None,
            &retry,
            &coordinator,
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("transient DeleteObjects failure should be retried");

        assert_eq!(deleted, (2, false));
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["POST", "POST"]
        );
    }

    #[tokio::test]
    async fn delete_retries_and_throttling_reach_the_deployment_summary() {
        // A throttled failure then a success: the delete coordinator has always waited
        // out the cooldown, but reported nothing, so a throttled deployment looked
        // identical in the ledger to an unthrottled one. Drive a real replayed retry
        // and assert the counters land on the summary's deleteObject section.
        let replay =
            StaticReplayClient::new(vec![error_event(503, "SlowDown"), delete_success_event()]);
        let state = replay_app_state(replay.clone());
        let stats = DeploymentStats::default();
        let keys = vec!["site/a.txt".to_string()];

        let deleted = delete_key_chunk(
            &state,
            "destination",
            &keys,
            Some(&stats),
            &retry_options(2, 0),
            &RetryCoordinator::new(),
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("a throttled DeleteObjects should be retried");

        assert_eq!(deleted, (1, false));
        let summary = stats.snapshot("Update", "success", &DeploymentRequest::for_test());
        assert_eq!(
            summary.delete_object.retry_attempts, 1,
            "the throttled attempt should be counted as a retry"
        );
        assert_eq!(
            summary.delete_object.throttled_attempts, 1,
            "a SlowDown response should be attributed to throttling, not a plain retry"
        );
        assert_eq!(
            summary.delete_object.throttle_cooldown_waits, 1,
            "the throttle path should record that it waited out a cooldown"
        );
    }

    #[tokio::test]
    async fn delete_objects_retries_only_retryable_object_errors() {
        let replay = StaticReplayClient::new(vec![
            delete_partial_error_event("site/retry.txt", "SlowDown"),
            delete_success_event(),
        ]);
        let state = replay_app_state(replay.clone());
        let retry = retry_options(2, 0);
        let coordinator = RetryCoordinator::new();
        let keys = vec!["site/done.txt".to_string(), "site/retry.txt".to_string()];

        let deleted = delete_key_chunk(
            &state,
            "destination",
            &keys,
            None,
            &retry,
            &coordinator,
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("retryable per-object errors should be retried");

        assert_eq!(deleted, (2, false));
        let requests = replay.actual_requests().collect::<Vec<_>>();
        let first_body = request_body(&requests[0]);
        let second_body = request_body(&requests[1]);
        assert!(first_body.contains("site/done.txt"));
        assert!(first_body.contains("site/retry.txt"));
        assert!(!second_body.contains("site/done.txt"));
        assert!(second_body.contains("site/retry.txt"));
    }

    #[tokio::test]
    async fn request_retry_preserves_the_narrowed_object_error_set() {
        let replay = StaticReplayClient::new(vec![
            delete_partial_error_event("site/retry.txt", "SlowDown"),
            error_event(500, "InternalError"),
            delete_success_event(),
        ]);
        let state = replay_app_state(replay.clone());
        let stats = DeploymentStats::default();
        let keys = vec!["site/done.txt".to_string(), "site/retry.txt".to_string()];

        let deleted = delete_key_chunk(
            &state,
            "destination",
            &keys,
            Some(&stats),
            &retry_options(3, 0),
            &RetryCoordinator::new(),
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("the narrowed request set should survive a request-level retry");

        assert_eq!(deleted, (2, false));
        let request_bodies = replay
            .actual_requests()
            .map(|request| request_body(&request))
            .collect::<Vec<_>>();
        assert_eq!(request_bodies.len(), 3);
        assert!(request_bodies[0].contains("site/done.txt"));
        assert!(request_bodies[0].contains("site/retry.txt"));
        for body in &request_bodies[1..] {
            assert!(!body.contains("site/done.txt"));
            assert!(body.contains("site/retry.txt"));
        }

        let summary = stats.snapshot("Update", "success", &DeploymentRequest::for_test());
        assert_eq!(summary.delete_object.sdk_calls, 3);
        assert_eq!(summary.delete_object.requested_objects, 4);
        assert_eq!(summary.delete_object.inferred_deleted_objects, 2);
        assert_eq!(summary.delete_object.retry_attempts, 2);
    }

    #[tokio::test(start_paused = true)]
    async fn delete_objects_does_not_wait_past_the_work_deadline() {
        let replay = StaticReplayClient::new(vec![error_event(500, "InternalError")]);
        let state = replay_app_state(replay.clone());
        let retry = retry_options(2, 30_000);
        let coordinator = RetryCoordinator::new();

        let error = delete_key_chunk(
            &state,
            "destination",
            &["site/a.txt".to_string()],
            None,
            &retry,
            &coordinator,
            tokio::time::Instant::now() + Duration::from_secs(1),
        )
        .await
        .expect_err("a retry beyond the work deadline must fail");

        let message = format!("{error:#}");
        assert!(message.contains("not retrying destination DeleteObjects"));
        assert!(message.contains("InternalError"));
        assert_eq!(replay.actual_requests().count(), 1);
    }

    #[tokio::test]
    async fn pagination_starts_the_next_list_before_deleting_the_current_page() {
        let replay = StaticReplayClient::new(vec![
            list_page_event("site/a.txt", true),
            list_page_event("site/b.txt", false),
            delete_success_event(),
            delete_success_event(),
        ]);
        let state = replay_app_state(replay.clone());

        let deleted = delete_listed_objects(
            &state,
            "destination",
            Some("site/"),
            None,
            &retry_options(1, 0),
            tokio::time::Instant::now() + Duration::from_secs(10),
            |_| true,
        )
        .await
        .expect("two paginated pages should be deleted");

        assert_eq!(deleted, 2);
        assert_eq!(
            replay
                .actual_requests()
                .map(|request| request.method().to_string())
                .collect::<Vec<_>>(),
            ["GET", "GET", "DELETE", "DELETE"]
        );
    }

    #[tokio::test]
    async fn cleanup_listing_errors_name_the_bucket_and_prefix() {
        let replay = StaticReplayClient::new(vec![error_event(500, "InternalError")]);
        let state = replay_app_state(replay.clone());

        let error = delete_listed_objects(
            &state,
            "destination",
            Some("site/"),
            None,
            &retry_options(1, 0),
            tokio::time::Instant::now() + Duration::from_secs(10),
            |_| false,
        )
        .await
        .expect_err("a listing failure must fail cleanup");

        let message = format!("{error:#}");
        assert!(
            message.contains("list destination bucket destination"),
            "listing error must name the bucket: {message}"
        );
        assert!(
            message.contains("prefix site/"),
            "listing error must name the prefix: {message}"
        );
    }

    #[tokio::test]
    async fn missing_bucket_during_cleanup_listing_warns_and_stays_non_fatal() {
        let logs = TestWriter::default();
        let replay = StaticReplayClient::new(vec![error_event(404, "NoSuchBucket")]);
        let state = replay_app_state(replay.clone());

        let _guard = tracing::subscriber::set_default(log_subscriber(logs.clone()));
        let deleted = delete_listed_objects(
            &state,
            "destination",
            Some("site/"),
            None,
            &retry_options(1, 0),
            tokio::time::Instant::now() + Duration::from_secs(10),
            |_| true,
        )
        .await
        .expect("a missing bucket during cleanup listing must stay non-fatal");
        drop(_guard);

        assert_eq!(deleted, 0);
        let output = String::from_utf8(logs.0.lock().expect("test log buffer").clone())
            .expect("UTF-8 tracing output");
        assert!(
            output.contains("does not exist during cleanup listing"),
            "missing bucket must be visible: {output}"
        );
        assert!(output.contains("destination"));
    }

    #[tokio::test]
    async fn missing_bucket_during_cleanup_deletion_warns_and_stays_non_fatal() {
        let logs = TestWriter::default();
        let replay = StaticReplayClient::new(vec![error_event(404, "NoSuchBucket")]);
        let state = replay_app_state(replay.clone());
        let coordinator = RetryCoordinator::new();

        let _guard = tracing::subscriber::set_default(log_subscriber(logs.clone()));
        let (deleted, bucket_missing) = delete_key_chunk(
            &state,
            "destination",
            &["site/a.txt".to_string()],
            None,
            &retry_options(1, 0),
            &coordinator,
            tokio::time::Instant::now() + Duration::from_secs(10),
        )
        .await
        .expect("a missing bucket during cleanup deletion must stay non-fatal");
        drop(_guard);

        assert_eq!(deleted, 0);
        assert!(bucket_missing);
        let output = String::from_utf8(logs.0.lock().expect("test log buffer").clone())
            .expect("UTF-8 tracing output");
        assert!(
            output.contains("does not exist during cleanup deletion"),
            "missing bucket must be visible: {output}"
        );
        assert!(output.contains("destination"));
    }

    #[test]
    fn normalize_etag_strips_quotes_and_lowercases() {
        assert_eq!(normalize_etag("\"A1B2C3\""), Some("a1b2c3".to_string()));
    }

    #[test]
    fn destination_entry_omits_non_manifest_metadata_and_identifies_stale_key() {
        let filters = compile_filters(&[], &[]).unwrap();
        let manifest = DeploymentManifest::new();
        let mut objects = HashMap::<String, DestinationObject>::new();

        let has_stale_candidate = record_destination_object(
            "site/old.txt",
            strip_destination_prefix("site/", "site/old.txt"),
            Some("\"ABC123\""),
            Some(10),
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: true,
            },
            &mut objects,
        );

        assert!(objects.is_empty());
        assert!(has_stale_candidate);
        assert!(stale_destination_key(
            "site/old.txt",
            "site/",
            &filters,
            &manifest
        ));
    }

    #[test]
    fn slash_run_aliases_cannot_satisfy_manifest_entries() {
        let filters = compile_filters(&[], &[]).unwrap();
        let mut manifest = DeploymentManifest::new();
        manifest.insert(
            "index.html".to_string(),
            PlannedObject {
                relative_key: "index.html".to_string(),
                expected_etag: None,
                action: PlannedAction::CopyObject {
                    source_index: 0,
                    size: None,
                },
            },
        );
        let mut objects = HashMap::<String, DestinationObject>::new();

        let has_stale_candidate = record_destination_object(
            "site//index.html",
            strip_destination_prefix("site/", "site//index.html"),
            Some("\"alias-etag\""),
            Some(10),
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: true,
            },
            &mut objects,
        );

        assert!(has_stale_candidate);
        assert!(objects.is_empty());
        assert!(stale_destination_key(
            "site//index.html",
            "site/",
            &filters,
            &manifest
        ));
    }

    #[test]
    fn child_to_parent_cleanup_protects_then_explicitly_cleans_the_old_namespace() {
        let filters = compile_filters(&[], &[]).unwrap();
        let mut manifest = DeploymentManifest::new();
        manifest.insert(
            "initial/current.txt".to_string(),
            PlannedObject {
                relative_key: "initial/current.txt".to_string(),
                expected_etag: None,
                action: PlannedAction::CopyObject {
                    source_index: 0,
                    size: None,
                },
            },
        );

        assert!(!unplanned_destination_key(
            "site/initial/old.txt",
            "site/",
            Some("site/initial/"),
            Some(&filters),
            &manifest,
        ));
        assert!(unplanned_destination_key(
            "site/initial/old.txt",
            "site/",
            None,
            None,
            &manifest,
        ));
        assert!(!unplanned_destination_key(
            "site/initial/current.txt",
            "site/",
            None,
            None,
            &manifest,
        ));
    }

    #[test]
    fn destination_entry_retains_only_manifest_metadata_and_excludes_filtered_stale_key() {
        let filters = compile_filters(&["*.map".to_string()], &[]).unwrap();
        let mut manifest = DeploymentManifest::new();
        manifest.insert(
            "keep.txt".to_string(),
            PlannedObject {
                relative_key: "keep.txt".to_string(),
                expected_etag: None,
                action: PlannedAction::CopyObject {
                    source_index: 0,
                    size: None,
                },
            },
        );
        let mut objects = HashMap::<String, DestinationObject>::new();

        let manifest_key_is_stale = record_destination_object(
            "site/keep.txt",
            strip_destination_prefix("site/", "site/keep.txt"),
            None,
            Some(1),
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: true,
            },
            &mut objects,
        );
        let excluded_key_is_stale = record_destination_object(
            "site/debug.map",
            strip_destination_prefix("site/", "site/debug.map"),
            None,
            Some(1),
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: true,
            },
            &mut objects,
        );

        assert!(objects.contains_key("keep.txt"));
        assert!(!objects.contains_key("debug.map"));
        assert!(!manifest_key_is_stale);
        assert!(!excluded_key_is_stale);
        assert!(!stale_destination_key(
            "site/keep.txt",
            "site/",
            &filters,
            &manifest
        ));
        assert!(!stale_destination_key(
            "site/debug.map",
            "site/",
            &filters,
            &manifest
        ));
    }

    #[test]
    fn destination_entry_ignores_empty_relative_key() {
        let filters = compile_filters(&[], &[]).unwrap();
        let manifest = DeploymentManifest::new();
        let mut objects = HashMap::<String, DestinationObject>::new();

        let has_stale_candidate = record_destination_object(
            "site/",
            strip_destination_prefix("site/", "site/"),
            None,
            None,
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: true,
            },
            &mut objects,
        );

        assert!(objects.is_empty());
        assert!(!has_stale_candidate);
    }

    #[test]
    fn destination_entry_does_not_detect_stale_keys_when_cleanup_is_disabled() {
        let filters = compile_filters(&[], &[]).unwrap();
        let manifest = DeploymentManifest::new();
        let mut objects = HashMap::<String, DestinationObject>::new();

        let has_stale_candidate = record_destination_object(
            "site/old.txt",
            strip_destination_prefix("site/", "site/old.txt"),
            None,
            Some(1),
            DestinationRecordContext {
                protected_namespace: None,
                filters: &filters,
                manifest: &manifest,
                detect_stale_candidates: false,
            },
            &mut objects,
        );

        assert!(objects.is_empty());
        assert!(!has_stale_candidate);
    }

    fn replay_app_state(replay: StaticReplayClient) -> AppState {
        crate::state::test_app_state_with_replay(replay)
    }

    fn retry_options(max_attempts: usize, delay_ms: u64) -> PutObjectRetryOptions {
        PutObjectRetryOptions {
            max_attempts,
            retry_base_delay_ms: delay_ms,
            retry_max_delay_ms: delay_ms,
            slowdown_retry_base_delay_ms: delay_ms,
            slowdown_retry_max_delay_ms: delay_ms,
            jitter: PutObjectRetryJitter::None,
        }
    }

    #[derive(Clone, Default)]
    struct TestWriter(Arc<Mutex<Vec<u8>>>);

    struct TestWriterGuard(Arc<Mutex<Vec<u8>>>);

    impl Write for TestWriterGuard {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .expect("test log buffer")
                .extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'writer> MakeWriter<'writer> for TestWriter {
        type Writer = TestWriterGuard;

        fn make_writer(&'writer self) -> Self::Writer {
            TestWriterGuard(Arc::clone(&self.0))
        }
    }

    fn log_subscriber(logs: TestWriter) -> impl tracing::Subscriber + Send + Sync + 'static {
        tracing_subscriber::registry().with(
            tracing_subscriber::fmt::layer()
                .without_time()
                .with_ansi(false)
                .with_writer(logs),
        )
    }

    fn replay_event(status: u16, body: impl Into<Vec<u8>>) -> ReplayEvent {
        ReplayEvent::new(
            Request::builder()
                .uri("https://s3.test/expected")
                .body(HttpBody::empty())
                .unwrap(),
            Response::builder()
                .status(status)
                .header("content-type", "application/xml")
                .body(HttpBody::from(body.into()))
                .unwrap(),
        )
    }

    fn error_event(status: u16, code: &str) -> ReplayEvent {
        replay_event(
            status,
            format!("<Error><Code>{code}</Code><Message>test error</Message></Error>"),
        )
    }

    fn delete_success_event() -> ReplayEvent {
        replay_event(
            200,
            br#"<DeleteResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"/>"#.to_vec(),
        )
    }

    fn delete_partial_error_event(key: &str, code: &str) -> ReplayEvent {
        replay_event(
            200,
            format!(
                "<DeleteResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Error><Key>{key}</Key><Code>{code}</Code><Message>retry</Message></Error></DeleteResult>"
            ),
        )
    }

    fn tagging_event(key: &str) -> ReplayEvent {
        replay_event(
            200,
            format!(
                "<Tagging xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><TagSet><Tag><Key>{key}</Key><Value>owned</Value></Tag></TagSet></Tagging>"
            ),
        )
    }

    fn list_page_event(key: &str, truncated: bool) -> ReplayEvent {
        replay_event(
            200,
            format!(
                "<ListBucketResult xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Name>destination</Name><Prefix>site/</Prefix><MaxKeys>1000</MaxKeys><IsTruncated>{truncated}</IsTruncated><Contents><Key>{key}</Key><Size>1</Size></Contents></ListBucketResult>"
            ),
        )
    }

    fn encoded_list_page_event(keys: &[&str], truncated: bool) -> ReplayEvent {
        let contents = keys
            .iter()
            .map(|key| format!("<Contents><Key>{key}</Key><Size>1</Size></Contents>"))
            .collect::<String>();
        replay_event(
            200,
            format!(
                "<ListBucketResult><EncodingType>url</EncodingType><IsTruncated>{truncated}</IsTruncated>{contents}</ListBucketResult>"
            ),
        )
    }

    /// A bucket listing that honours `prefix` and `start-after` and pages by 1,000
    /// keys, recording each request's `start-after`.
    fn listing_state(
        keys: Arc<Vec<String>>,
        start_afters: Arc<Mutex<Vec<Option<String>>>>,
    ) -> AppState {
        let http = HttpClient::from_handler(move |request| {
            let uri_str = request.uri();
            let query = uri_str.split_once('?').map_or("", |(_, q)| q);
            let parameter = |name: &str| {
                query.split('&').find_map(|pair| {
                    let (key, value) = pair.split_once('=')?;
                    (key == name).then(|| urlencoding::decode(value).unwrap().into_owned())
                })
            };
            let prefix = parameter("prefix").unwrap_or_default();
            let start_after = parameter("start-after");
            start_afters.lock().unwrap().push(start_after.clone());
            let mut matching = keys
                .iter()
                .filter(|key| key.starts_with(&prefix))
                .filter(|key| {
                    start_after
                        .as_deref()
                        .is_none_or(|after| key.as_str() > after)
                });
            let page = matching.by_ref().take(1000).collect::<Vec<_>>();
            let truncated = matching.next().is_some();
            let contents = page
                .iter()
                .map(|key| {
                    format!("<Contents><Key>{key}</Key><ETag>&quot;e&quot;</ETag><Size>1</Size></Contents>")
                })
                .collect::<String>();
            Response::builder()
                .status(200)
                .body(HttpBody::from(format!(
                    "<ListBucketResult><EncodingType>url</EncodingType><IsTruncated>{truncated}</IsTruncated>{contents}</ListBucketResult>"
                )))
                .unwrap()
        });
        crate::state::test_app_state_with_http(http)
    }

    #[tokio::test]
    async fn a_large_namespace_is_listed_as_concurrent_ranges_with_the_same_result() {
        const MANIFEST_KEYS: usize = 5_000;
        let mut manifest = DeploymentManifest::new();
        for index in 0..MANIFEST_KEYS {
            let relative_key = format!("k{index:05}");
            manifest.insert(
                relative_key.clone(),
                PlannedObject {
                    relative_key,
                    expected_etag: None,
                    action: PlannedAction::CopyObject {
                        source_index: 0,
                        size: Some(1),
                    },
                },
            );
        }
        // Every third manifest key is already deployed, every seventh index also has a
        // stale neighbour, and keys outside the namespace must never be listed.
        let mut bucket = vec!["other/k00001".to_string(), "sitf".to_string()];
        let mut expected_stale = Vec::new();
        for index in 0..MANIFEST_KEYS {
            if index % 3 == 0 {
                bucket.push(format!("site/k{index:05}"));
            }
            if index % 7 == 0 {
                let stale = format!("site/k{index:05}-stale");
                bucket.push(stale.clone());
                expected_stale.push(stale);
            }
        }
        bucket.push("site/zzz-stale".to_string());
        expected_stale.push("site/zzz-stale".to_string());
        bucket.sort();
        let start_afters = Arc::new(Mutex::new(Vec::new()));
        let state = listing_state(Arc::new(bucket), Arc::clone(&start_afters));
        let request = DeploymentRequest::for_test();
        let stats = DeploymentStats::default();
        let filters = compile_filters(&[], &[]).unwrap();

        let plan =
            super::plan_destination(&state, &request, None, None, &filters, &manifest, &stats)
                .await
                .expect("segmented listing succeeds");

        assert_eq!(plan.objects.len(), MANIFEST_KEYS.div_ceil(3));
        assert!(
            plan.objects
                .keys()
                .all(|key| key[1..].parse::<usize>().unwrap() % 3 == 0)
        );
        let mut stale = plan.current_stale.keys().unwrap().to_vec();
        stale.sort();
        assert_eq!(stale, expected_stale);
        assert!(plan.previous_stale.keys().unwrap().is_empty());
        let start_afters = start_afters.lock().unwrap();
        assert!(
            start_afters.iter().any(|after| after.is_some()),
            "multiple segmented ranges must start after manifest boundaries: {start_afters:?}"
        );
        assert!(
            start_afters.len() > (MANIFEST_KEYS.div_ceil(3) + expected_stale.len()).div_ceil(1000),
            "ranges are listed separately"
        );
    }

    #[tokio::test]
    async fn retained_keys_beyond_one_request_are_deleted_in_concurrent_chunks() {
        let keys = (0..2_500)
            .map(|index| format!("site/stale-{index:04}"))
            .collect::<Vec<_>>();
        // 2,500 keys split into 10 concurrent sub-batches of 250 keys each.
        let replay = StaticReplayClient::new((0..10).map(|_| delete_success_event()).collect());
        let state = replay_app_state(replay.clone());
        let stats = DeploymentStats::default();

        let deleted = super::delete_keys_optional_stats(
            &state,
            "destination",
            &keys,
            Some(&stats),
            &retry_options(1, 0),
            &RetryCoordinator::new(),
            tokio::time::Instant::now() + Duration::from_secs(60),
        )
        .await
        .expect("chunked delete succeeds");

        assert_eq!(deleted, 2_500);
        let requested = replay
            .actual_requests()
            .map(|request| request_body(&request).matches("<Key>").count())
            .collect::<Vec<_>>();
        assert_eq!(requested, vec![250; 10]);
    }

    #[test]
    fn listing_segments_partition_at_manifest_boundaries() {
        let mut manifest = DeploymentManifest::new();
        for index in 0..500 {
            let relative_key = format!("k{index:04}");
            manifest.insert(
                relative_key.clone(),
                PlannedObject {
                    relative_key,
                    expected_etag: None,
                    action: PlannedAction::CopyObject {
                        source_index: 0,
                        size: Some(1),
                    },
                },
            );
        }
        assert_eq!(
            super::listing_segments(Some("site/"), &manifest),
            vec![
                (None, Some("site/k0250".to_string())),
                (Some("site/k0250".to_string()), None),
            ]
        );
        manifest.retain(|key, _| key.as_str() < "k0499");
        assert_eq!(
            super::listing_segments(Some("site/"), &manifest),
            vec![(None, None)]
        );
    }

    fn request_body(request: &RecordedRequest) -> String {
        String::from_utf8_lossy(request.body_bytes()).into_owned()
    }
}
