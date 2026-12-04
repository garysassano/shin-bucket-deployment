//! Criterion bench for the per-entry source planning loop (workstream N-3).

use std::hint::black_box;
use std::io::{Cursor, Write};
use std::time::{Duration, Instant};

use aws_lc_rs::digest::{SHA256, digest};
use bytes::Bytes;
use criterion::{Criterion, criterion_group, criterion_main};
use shin_bucket_deployment_handler::bench_internals;
use shin_bucket_deployment_handler::bench_internals::{BenchEntry, BenchPayloadKind};
use tokio::runtime::Builder as RuntimeBuilder;
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

const DESTINATION_PREFIX: &str = "site";

struct XorShift32(u32);

impl XorShift32 {
    fn seeded(path: &str) -> Self {
        let mut state: u32 = 2_166_136_261;
        for byte in path.bytes() {
            state ^= u32::from(byte);
            state = state.wrapping_mul(16_777_619);
        }
        XorShift32(state)
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

fn text_payload(path: &str, size: u64) -> Vec<u8> {
    let mut random = XorShift32::seeded(path);
    let mut payload = Vec::with_capacity(size as usize);
    let _ = writeln!(payload, "/* {path} */");
    while (payload.len() as u64) < size {
        let name = format!("{:x}", random.next());
        let class = format!("{:x}", random.next());
        let _ = writeln!(
            payload,
            "export const r{name}=()=>h('div',{{className:'{class}'}});"
        );
    }
    payload.truncate(size as usize);
    payload
}

fn binary_payload(path: &str, size: u64) -> Vec<u8> {
    let mut random = XorShift32::seeded(path);
    let mut payload = Vec::with_capacity(size as usize);
    while (payload.len() as u64) < size {
        payload.extend_from_slice(&random.next().to_le_bytes());
    }
    payload.truncate(size as usize);
    payload
}

fn build_mixed_zip(entries: &[BenchEntry], catalog_json: Option<&[u8]>) -> Vec<u8> {
    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for spec in entries {
        writer.start_file(&spec.relative_key, options).unwrap();
        let payload = match spec.kind {
            BenchPayloadKind::Text => text_payload(&spec.relative_key, spec.size),
            BenchPayloadKind::Binary => binary_payload(&spec.relative_key, spec.size),
        };
        writer.write_all(&payload).unwrap();
    }
    if let Some(catalog) = catalog_json {
        writer
            .start_file(bench_internals::EMBEDDED_CATALOG_PATH, options)
            .unwrap();
        writer.write_all(catalog).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn catalog_json(entries: &[BenchEntry]) -> Vec<u8> {
    let mut json = String::from(r#"{"version":1,"entries":["#);
    for (index, spec) in entries.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            r#"{{"path":"{}","size":{},"md5":"{}"}}"#,
            spec.relative_key,
            spec.size,
            "0".repeat(32)
        ));
    }
    json.push_str("]}");
    json.into_bytes()
}

fn sha256_array(bytes: &[u8]) -> [u8; 32] {
    let hash = digest(&SHA256, bytes);
    let mut out = [0_u8; 32];
    out.copy_from_slice(hash.as_ref());
    out
}

fn bench_planning_run(c: &mut Criterion, group: &str, trusted: bool) {
    let entries = bench_internals::mixed_entries();
    let catalog = trusted.then(|| catalog_json(&entries));
    let zip = Bytes::from(build_mixed_zip(&entries, catalog.as_deref()));
    let catalog_sha256 = catalog.as_deref().map(sha256_array);
    let planning = bench_internals::PlanningBench::new(catalog_sha256);
    let runtime = RuntimeBuilder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    let mut entries_micros_total = 0_u64;
    let mut runs = 0_u64;
    c.bench_function(group, |bencher| {
        bencher.iter_custom(|iters| {
            let mut total = Duration::ZERO;
            for _ in 0..iters {
                let started = Instant::now();
                let outcome = runtime.block_on(planning.run_with_zip(&zip));
                let elapsed = started.elapsed();
                black_box(outcome.manifest_len);
                total += elapsed;
                entries_micros_total += outcome.plan_entries_micros;
                runs += 1;
            }
            total
        });
    });
    if runs > 0 {
        let mean_run = entries_micros_total as f64 / runs as f64;
        let mean_per_entry = mean_run / 442.0;
        println!(
            "[{group}] internal planEntries timer over {runs} runs: \
             mean {mean_run:.1} µs per 442-entry archive, {mean_per_entry:.3} µs per entry"
        );
    }
}

fn bench_planning_run_untrusted(c: &mut Criterion) {
    bench_planning_run(
        c,
        "plan_entries/whole_planning_run_untrusted_442_mixed",
        false,
    );
}

fn bench_planning_run_trusted(c: &mut Criterion) {
    bench_planning_run(c, "plan_entries/whole_planning_run_trusted_442_mixed", true);
}

fn bench_collect_zip_entry_plans(c: &mut Criterion) {
    let fixture = bench_internals::mixed_entries();
    let collect = bench_internals::CollectPlansBench::from_entries(&fixture);
    c.bench_function(
        "plan_entries/collect_zip_entry_plans_442_mixed",
        |bencher| {
            bencher.iter(|| black_box(collect.collect(DESTINATION_PREFIX)));
        },
    );
}

fn bench_key_lifecycle_100_000(c: &mut Criterion) {
    let lifecycle = bench_internals::KeyLifecycleBench::large();
    let mut group = c.benchmark_group("plan_entries/key_lifecycle_100000");
    group.sample_size(10);
    group.warm_up_time(Duration::from_secs(1));
    group.measurement_time(Duration::from_secs(10));
    group.bench_function("build_manifest_and_transfer_plans", |bencher| {
        bencher.iter(|| black_box(lifecycle.run(DESTINATION_PREFIX)));
    });
    group.finish();
}

criterion_group!(
    plan_entries_benches,
    bench_planning_run_untrusted,
    bench_planning_run_trusted,
    bench_collect_zip_entry_plans,
    bench_key_lifecycle_100_000
);
criterion_main!(plan_entries_benches);
