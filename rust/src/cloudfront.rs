use std::time::Duration;

use anyhow::{Context, Result, anyhow, ensure};
use tokio::time::{Instant, sleep_until, timeout_at};

use crate::s3::retry::{capped_exponential_backoff_millis, full_jitter_delay};
use crate::state::AppState;

/// Progressive poll cadence: CloudFront invalidations routinely complete in 3–10 seconds,
/// so polling progressively (3 s -> 5 s -> 10 s -> 20 s) finishes much sooner than a flat
/// 20 s first wait while staying gentle on longer-running invalidations.
const PROGRESSIVE_POLL_BASE_SECS: &[u64] = &[3, 5, 10, 20];
const INVALIDATION_POLL_INTERVAL: Duration = Duration::from_secs(20);
/// Jitter added to each poll so stacks deploying many distributions at once do not
/// synchronize their GetInvalidation cadence.
const INVALIDATION_POLL_JITTER: Duration = Duration::from_secs(3);
const CREATE_MAX_RETRIES: usize = 3;
const CREATE_RETRY_BASE_DELAY_MS: u64 = 1_000;
const CREATE_RETRY_MAX_DELAY_MS: u64 = 10_000;
const MAX_INVALIDATION_PATH_CHARACTERS: usize = 4_000;
const MAX_INVALIDATION_PATHS: usize = 3_000;
const MAX_WILDCARD_INVALIDATION_PATHS: usize = 15;
const TOO_MANY_INVALIDATIONS_IN_PROGRESS: &str = "TooManyInvalidationsInProgress";

pub(crate) struct CreatedInvalidation {
    distribution_id: String,
    invalidation_id: String,
    missing_distribution_is_success: bool,
}

pub(crate) async fn create_invalidation(
    state: &AppState,
    distribution_id: &str,
    distribution_paths: &[String],
    wait_for_completion: bool,
    caller_reference: &str,
    missing_distribution_is_success: bool,
    deadline: Instant,
) -> Result<Option<CreatedInvalidation>> {
    let _quantity = validate_invalidation_paths(distribution_paths)?;

    let mut attempt = 0_usize;
    let invalidation_id = loop {
        match timeout_at(
            deadline,
            state.cloudfront.create_invalidation(
                distribution_id,
                caller_reference,
                distribution_paths,
            ),
        )
        .await
        .context("CloudFront invalidation creation exceeded the deployment work deadline")?
        {
            Ok(id) => break id,
            Err(error)
                if missing_distribution_is_success
                    && error.service_code() == Some("NoSuchDistribution") =>
            {
                return Ok(None);
            }
            Err(error) if error.service_code() == Some(TOO_MANY_INVALIDATIONS_IN_PROGRESS) => {
                let Some(retry_at) =
                    next_wait_before_deadline(Instant::now(), deadline, capacity_retry_interval())
                else {
                    return Err(error).context(
                        "CloudFront invalidation capacity did not free up before the deployment work deadline",
                    );
                };
                tracing::warn!(
                    "CloudFront has too many invalidations in progress for the distribution; retrying"
                );
                sleep_until(retry_at).await;
            }
            Err(error)
                if error.is_retryable_status_or_transport() && attempt < CREATE_MAX_RETRIES =>
            {
                attempt += 1;
                let delay = create_retry_delay(attempt, fastrand::u64(..));
                let Some(retry_at) = next_wait_before_deadline(Instant::now(), deadline, delay)
                else {
                    return Err(error.into());
                };
                sleep_until(retry_at).await;
            }
            Err(error) => return Err(error.into()),
        }
    };

    if !wait_for_completion {
        return Ok(None);
    }

    Ok(Some(CreatedInvalidation {
        distribution_id: distribution_id.to_string(),
        invalidation_id,
        missing_distribution_is_success,
    }))
}

pub(crate) async fn wait_for_invalidation(
    state: &AppState,
    created: CreatedInvalidation,
    deadline: Instant,
) -> Result<()> {
    let mut poll_index = 0_usize;
    loop {
        sleep_until(next_poll_at(Instant::now(), deadline, poll_index)?).await;
        poll_index = poll_index.saturating_add(1);

        let status = match timeout_at(
            deadline,
            state
                .cloudfront
                .get_invalidation_status(&created.distribution_id, &created.invalidation_id),
        )
        .await
        .context("CloudFront invalidation polling exceeded the deployment work deadline")?
        {
            Ok(status) => status,
            Err(error)
                if created.missing_distribution_is_success
                    && error.service_code() == Some("NoSuchDistribution") =>
            {
                return Ok(());
            }
            Err(error) if error.is_retryable_status_or_transport() => {
                tracing::warn!("transient CloudFront GetInvalidation error; retrying on next poll");
                continue;
            }
            Err(error) => return Err(error.into()),
        };

        if status.eq_ignore_ascii_case("Completed") {
            return Ok(());
        }
    }
}

fn next_poll_at(now: Instant, deadline: Instant, poll_index: usize) -> Result<Instant> {
    ensure!(
        now < deadline,
        "CloudFront invalidation polling exceeded the deployment work deadline"
    );
    next_wait_before_deadline(now, deadline, poll_interval(poll_index)).ok_or_else(|| {
        anyhow!("CloudFront invalidation did not complete before the deployment work deadline")
    })
}

fn next_wait_before_deadline(
    now: Instant,
    deadline: Instant,
    interval: Duration,
) -> Option<Instant> {
    now.checked_add(interval).filter(|wake| *wake < deadline)
}

fn poll_interval(poll_index: usize) -> Duration {
    let base_secs = PROGRESSIVE_POLL_BASE_SECS
        .get(poll_index)
        .copied()
        .unwrap_or_else(|| INVALIDATION_POLL_INTERVAL.as_secs());
    Duration::from_secs(base_secs)
        + Duration::from_millis(fastrand::u64(
            0..=INVALIDATION_POLL_JITTER.as_millis() as u64,
        ))
}

fn capacity_retry_interval() -> Duration {
    INVALIDATION_POLL_INTERVAL
        + Duration::from_millis(fastrand::u64(
            0..=INVALIDATION_POLL_JITTER.as_millis() as u64,
        ))
}

fn create_retry_delay(attempt: usize, sample: u64) -> Duration {
    let cap = capped_exponential_backoff_millis(
        attempt,
        CREATE_RETRY_BASE_DELAY_MS,
        CREATE_RETRY_MAX_DELAY_MS,
    );
    full_jitter_delay(cap, sample)
}

pub(crate) fn validate_invalidation_paths(paths: &[String]) -> Result<i32> {
    ensure!(
        !paths.is_empty(),
        "CloudFront invalidation requires at least one path"
    );
    let wildcard_path_count = paths.iter().filter(|path| path.ends_with('*')).count();
    ensure!(
        paths.len() - wildcard_path_count <= MAX_INVALIDATION_PATHS,
        "CloudFront invalidation exceeds the maximum of {MAX_INVALIDATION_PATHS} non-wildcard paths"
    );
    ensure!(
        wildcard_path_count <= MAX_WILDCARD_INVALIDATION_PATHS,
        "CloudFront invalidation exceeds the maximum of {MAX_WILDCARD_INVALIDATION_PATHS} wildcard paths"
    );
    let quantity = invalidation_quantity(paths.len())?;

    for (index, path) in paths.iter().enumerate() {
        ensure!(
            path.starts_with('/'),
            "CloudFront invalidation path {} must start with `/`",
            index + 1
        );
        let characters = path.chars().count();
        ensure!(
            characters <= MAX_INVALIDATION_PATH_CHARACTERS,
            "CloudFront invalidation path {} is {characters} characters; the maximum is {MAX_INVALIDATION_PATH_CHARACTERS}",
            index + 1
        );
        ensure!(
            !path.chars().any(char::is_control),
            "CloudFront invalidation path {} contains a control character",
            index + 1
        );
        ensure!(
            !contains_unsupported_tilde(path),
            "CloudFront invalidation path {} contains `~`, which CloudFront does not support for invalidations, URL-encoded or not",
            index + 1
        );
    }

    Ok(quantity)
}

fn contains_unsupported_tilde(path: &str) -> bool {
    path.contains('~')
        || path.as_bytes().windows(3).any(|window| {
            window[0] == b'%' && window[1] == b'7' && window[2].eq_ignore_ascii_case(&b'e')
        })
}

fn invalidation_quantity(path_count: usize) -> Result<i32> {
    i32::try_from(path_count).context(
        "CloudFront invalidation path count exceeds the signed 32-bit Quantity field limit",
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::time::Instant;

    use crate::aws::{HttpBody, ReplayEvent, StaticReplayClient};
    use crate::state::AppState;

    use super::{
        CREATE_RETRY_BASE_DELAY_MS, CREATE_RETRY_MAX_DELAY_MS, INVALIDATION_POLL_INTERVAL,
        INVALIDATION_POLL_JITTER, MAX_INVALIDATION_PATH_CHARACTERS, MAX_INVALIDATION_PATHS,
        MAX_WILDCARD_INVALIDATION_PATHS, PROGRESSIVE_POLL_BASE_SECS, create_invalidation,
        create_retry_delay, invalidation_quantity, next_poll_at, poll_interval,
        validate_invalidation_paths,
    };

    #[test]
    fn invalidation_paths_accept_the_documented_maximum_length() {
        let path = format!("/{}", "a".repeat(MAX_INVALIDATION_PATH_CHARACTERS - 1));
        assert_eq!(validate_invalidation_paths(&[path]).expect("valid path"), 1);
    }

    #[test]
    fn invalidation_paths_reject_empty_missing_slash_and_oversized_values() {
        assert!(validate_invalidation_paths(&[]).is_err());
        assert!(validate_invalidation_paths(&["index.html".to_string()]).is_err());
        let path = format!("/{}", "a".repeat(MAX_INVALIDATION_PATH_CHARACTERS));
        assert!(validate_invalidation_paths(&[path]).is_err());
    }

    #[test]
    fn invalidation_paths_reject_the_tilde_in_every_spelling() {
        for path in ["/~user/*", "/a/%7Euser/*", "/a/%7euser/*", "/trailing~"] {
            assert!(
                validate_invalidation_paths(&[path.to_string()]).is_err(),
                "`{path}` must be rejected"
            );
        }
        assert_eq!(
            validate_invalidation_paths(&["/a/%7Db/*".to_string()]).expect("valid path"),
            1
        );
        assert_eq!(
            validate_invalidation_paths(&["/a/%7.txt".to_string()]).expect("valid path"),
            1
        );
    }

    #[test]
    fn invalidation_paths_reject_control_characters() {
        for path in ["/line\nbreak", "/delete\u{7f}", "/c1\u{85}"] {
            assert!(
                validate_invalidation_paths(&[path.to_string()]).is_err(),
                "`{path:?}` must be rejected"
            );
        }
    }

    #[test]
    fn invalidation_paths_enforce_the_documented_batch_limits() {
        let max_paths = vec!["/a".to_string(); MAX_INVALIDATION_PATHS];
        assert_eq!(
            validate_invalidation_paths(&max_paths).expect("valid path count"),
            MAX_INVALIDATION_PATHS as i32
        );
        let too_many_paths = vec!["/a".to_string(); MAX_INVALIDATION_PATHS + 1];
        assert!(validate_invalidation_paths(&too_many_paths).is_err());

        let max_wildcards = vec!["/*".to_string(); MAX_WILDCARD_INVALIDATION_PATHS];
        assert_eq!(
            validate_invalidation_paths(&max_wildcards).expect("valid wildcard count"),
            MAX_WILDCARD_INVALIDATION_PATHS as i32
        );
        let too_many_wildcards = vec!["/*".to_string(); MAX_WILDCARD_INVALIDATION_PATHS + 1];
        assert!(validate_invalidation_paths(&too_many_wildcards).is_err());

        let literal_stars = vec!["/a*b".to_string(); MAX_WILDCARD_INVALIDATION_PATHS + 1];
        assert!(validate_invalidation_paths(&literal_stars).is_ok());
    }

    #[test]
    fn invalidation_paths_keep_wildcard_paths_out_of_the_file_quota() {
        let mut mixed = vec!["/a".to_string(); MAX_INVALIDATION_PATHS];
        mixed.extend(vec!["/*".to_string(); MAX_WILDCARD_INVALIDATION_PATHS]);
        assert_eq!(
            validate_invalidation_paths(&mixed).expect("valid mixed request"),
            (MAX_INVALIDATION_PATHS + MAX_WILDCARD_INVALIDATION_PATHS) as i32
        );
        let mut too_many = vec!["/a".to_string(); MAX_INVALIDATION_PATHS + 1];
        too_many.extend(vec!["/*".to_string(); MAX_WILDCARD_INVALIDATION_PATHS]);
        assert!(validate_invalidation_paths(&too_many).is_err());
    }

    #[test]
    fn invalidation_path_count_must_fit_the_serialized_quantity_field() {
        assert_eq!(
            invalidation_quantity(i32::MAX as usize).expect("valid count"),
            i32::MAX
        );
        assert!(invalidation_quantity(i32::MAX as usize + 1).is_err());
    }

    #[test]
    fn invalidation_polling_never_sleeps_to_or_past_the_work_deadline() {
        let now = Instant::now();
        let first_base = Duration::from_secs(PROGRESSIVE_POLL_BASE_SECS[0]);
        let generous_deadline =
            now + first_base + INVALIDATION_POLL_JITTER + Duration::from_secs(1);
        let next = next_poll_at(now, generous_deadline, 0).expect("room for another poll");

        assert!(next >= now + first_base);
        assert!(next <= now + first_base + INVALIDATION_POLL_JITTER);
        assert!(next_poll_at(now, now + first_base, 0).is_err());
        assert!(next_poll_at(now, now, 0).is_err());
    }

    fn cloudfront_replay_state(replay: StaticReplayClient) -> AppState {
        crate::state::test_app_state_with_replay(replay)
    }

    fn cloudfront_event(status: u16, body: &str) -> ReplayEvent {
        ReplayEvent::new(
            http::Request::builder()
                .uri("https://cloudfront.test/expected")
                .body(HttpBody::empty())
                .unwrap(),
            http::Response::builder()
                .status(status)
                .header("content-type", "text/xml")
                .body(HttpBody::from(body.to_string()))
                .unwrap(),
        )
    }

    fn too_many_invalidations_event() -> ReplayEvent {
        cloudfront_event(
            400,
            r#"<?xml version="1.0"?><ErrorResponse xmlns="http://cloudfront.amazonaws.com/doc/2020-05-31/"><Error><Type>Sender</Type><Code>TooManyInvalidationsInProgress</Code><Message>busy</Message></Error><RequestId>request</RequestId></ErrorResponse>"#,
        )
    }

    fn created_invalidation_event() -> ReplayEvent {
        cloudfront_event(
            201,
            r#"<?xml version="1.0"?><Invalidation xmlns="http://cloudfront.amazonaws.com/doc/2020-05-31/"><Id>INVALIDATION</Id><Status>InProgress</Status><CreateTime>2026-01-01T00:00:00Z</CreateTime><InvalidationBatch><Paths><Quantity>1</Quantity><Items><Path>/*</Path></Items></Paths><CallerReference>reference</CallerReference></InvalidationBatch></Invalidation>"#,
        )
    }

    #[tokio::test(start_paused = true)]
    async fn invalidation_creation_waits_out_too_many_invalidations_in_progress() {
        let replay = StaticReplayClient::new(vec![
            too_many_invalidations_event(),
            created_invalidation_event(),
        ]);
        let state = cloudfront_replay_state(replay.clone());
        let started = Instant::now();

        let created = create_invalidation(
            &state,
            "DISTRIBUTION",
            &["/*".to_string()],
            true,
            "reference",
            false,
            started + Duration::from_secs(120),
        )
        .await
        .expect("the retry should create the invalidation")
        .expect("waiting for completion returns the invalidation");

        assert_eq!(created.invalidation_id, "INVALIDATION");
        assert_eq!(replay.actual_requests().count(), 2);
        assert!(started.elapsed() >= INVALIDATION_POLL_INTERVAL);
    }

    #[tokio::test(start_paused = true)]
    async fn invalidation_creation_stops_retrying_before_the_work_deadline() {
        let replay = StaticReplayClient::new(vec![too_many_invalidations_event()]);
        let state = cloudfront_replay_state(replay.clone());

        let error = match create_invalidation(
            &state,
            "DISTRIBUTION",
            &["/*".to_string()],
            true,
            "reference",
            false,
            Instant::now() + INVALIDATION_POLL_INTERVAL,
        )
        .await
        {
            Ok(_) => panic!("a retry that cannot finish before the deadline must not be attempted"),
            Err(error) => error,
        };

        assert!(format!("{error:#}").contains("capacity did not free up"));
        assert_eq!(replay.actual_requests().count(), 1);
    }

    #[test]
    fn invalidation_poll_interval_progresses_and_stays_within_jitter_band() {
        for (index, &base_secs) in PROGRESSIVE_POLL_BASE_SECS.iter().enumerate() {
            let base = Duration::from_secs(base_secs);
            for _ in 0..16 {
                let interval = poll_interval(index);
                assert!(interval >= base);
                assert!(interval <= base + INVALIDATION_POLL_JITTER);
            }
        }
        let steady = poll_interval(99);
        assert!(steady >= INVALIDATION_POLL_INTERVAL);
        assert!(steady <= INVALIDATION_POLL_INTERVAL + INVALIDATION_POLL_JITTER);
    }

    #[test]
    fn create_retry_delay_uses_capped_exponential_full_jitter() {
        for attempt in 1_usize..=5 {
            let expected_cap = CREATE_RETRY_BASE_DELAY_MS
                .saturating_mul(1_u64 << attempt.saturating_sub(1).min(16))
                .min(CREATE_RETRY_MAX_DELAY_MS);
            assert_eq!(create_retry_delay(attempt, 0), Duration::ZERO);
            assert_eq!(
                create_retry_delay(attempt, expected_cap),
                Duration::from_millis(expected_cap)
            );
            assert_eq!(
                create_retry_delay(attempt, expected_cap + 1),
                Duration::ZERO
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn invalidation_creation_retries_transient_5xx_with_backoff() {
        let replay = StaticReplayClient::new(vec![
            cloudfront_event(
                503,
                "<ErrorResponse><Error><Code>ServiceUnavailable</Code></Error></ErrorResponse>",
            ),
            cloudfront_event(
                500,
                "<ErrorResponse><Error><Code>InternalError</Code></Error></ErrorResponse>",
            ),
            created_invalidation_event(),
        ]);
        let state = cloudfront_replay_state(replay.clone());
        let started = Instant::now();

        let created = create_invalidation(
            &state,
            "DISTRIBUTION",
            &["/*".to_string()],
            true,
            "reference",
            false,
            started + Duration::from_secs(60),
        )
        .await
        .expect("transient 5xx retries should succeed")
        .expect("waiting returns invalidation");

        assert_eq!(created.invalidation_id, "INVALIDATION");
        assert_eq!(replay.actual_requests().count(), 3);
    }
}
