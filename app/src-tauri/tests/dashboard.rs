//! Phase 4 dashboard data, live reload, and load time.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tjm_health_app_lib::{dashboard, watch};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/hr-core/tests/fixtures/v1")
}

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let p = std::env::temp_dir().join(format!("hr-dash-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Temp(p)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

#[test]
fn v1_fixture_views() {
    let d = dashboard::load_person(&fixture(), "ana", "2026-08-01").unwrap();

    // Open actions only, overdue first (both are overdue on 2026-08-01;
    // then by due date).
    let ids: Vec<&str> = d.actions.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["hbv-viral-load", "iron-studies"]);
    assert!(d.actions.iter().all(|a| a.overdue));
    assert_eq!(d.actions[0].origin, "ai");
    assert_eq!(
        d.actions[0].source.as_deref(),
        Some("people/ana/analyses/2026-06-20_check-up-review.md")
    );

    // Problems: active and monitoring only.
    assert!(d.problems.iter().all(|p| p.status != "resolved"));
    assert!(!d.problems.is_empty());

    // Timeline: five event files; every timeline.md line links to one of
    // them, so none is added twice.
    assert_eq!(d.timeline.len(), 5);
    assert!(d.timeline.iter().all(|t| !t.from_timeline));
    assert_eq!(d.timeline[0].kind, "analysis");
    let lab = d.timeline.iter().find(|t| t.date == "2026-01-10").unwrap();
    assert_eq!(
        lab.attachments,
        ["people/ana/attachments/2026-01-10_lab-check-up.pdf"]
    );
    assert_eq!(d.analyses.len(), 1);

    // Labs grouped by panel in reference order.
    let panels: Vec<&str> = d.labs.iter().map(|p| p.panel.as_str()).collect();
    assert_eq!(
        panels,
        ["lipids", "cbc", "inflammation", "serology", "vitamins"]
    );
    let vitd = &d.labs[4].analytes[0];
    assert_eq!(vitd.unit, "ng/mL");
    assert_eq!(vitd.points.len(), 2);
    assert!(vitd.points[1].converted);
    let hbsag = &d.labs[3].analytes[0];
    assert!(hbsag.points.is_empty());
    assert_eq!(hbsag.rows[0].off_chart.as_deref(), Some("qualitativo"));
    let crp = &d.labs[2].analytes[0];
    assert_eq!(crp.points[0].comparator.as_deref(), Some("<"));

    assert_eq!(d.inbox_count, 1);
}

#[test]
fn timeline_line_without_event_is_kept() {
    let t = Temp::new("timeline");
    copy_tree(&fixture(), &t.0);
    let tl = t.0.join("people/ana/timeline.md");
    let mut text = fs::read_to_string(&tl).unwrap();
    text.push_str("- 2025-05-01 — visit — Consulta antiga — sem arquivo\n");
    fs::write(&tl, text).unwrap();
    let d = dashboard::load_person(&t.0, "ana", "2026-08-01").unwrap();
    assert_eq!(d.timeline.len(), 6);
    let old = d.timeline.last().unwrap();
    assert!(old.from_timeline);
    assert_eq!(old.path, None);
}

#[test]
fn csv_edit_is_reported_within_two_seconds() {
    let t = Temp::new("watch");
    copy_tree(&fixture(), &t.0);
    let (tx, rx) = mpsc::channel();
    let _w = watch::watch(&t.0, move |c| {
        let _ = tx.send(c);
    })
    .unwrap();
    std::thread::sleep(Duration::from_millis(200));
    let csv = t.0.join("people/ana/measurements.csv");
    let start = Instant::now();
    let mut text = fs::read_to_string(&csv).unwrap();
    text.push_str("2026-07-01,weight,60.9,kg,manhã,balança,\n");
    fs::write(&csv, text).unwrap();
    let change = rx
        .recv_timeout(Duration::from_secs(2))
        .expect("no event within 2 s");
    assert!(start.elapsed() < Duration::from_secs(2));
    assert_eq!(change.people, ["ana"]);
}

/// Spec: a full person reload stays under 200 ms with ~500 lab rows and
/// ~100 events. Run with
/// `cargo test --release -p tjm-health-app --test dashboard -- --ignored --nocapture`.
#[test]
#[ignore]
fn reload_time_at_scale() {
    let t = Temp::new("perf");
    copy_tree(&fixture(), &t.0);
    let person = t.0.join("people/ana");
    let mut csv = fs::read_to_string(person.join("exams/labs/lab-results.csv")).unwrap();
    for i in 0..500 {
        let (y, m, d) = (2000 + i / 300, 1 + (i / 28) % 12, 1 + i % 28);
        csv.push_str(&format!(
            "{y}-{m:02}-{d:02},hemoglobin,Hemoglobina,{}.{},g/dL,12,16,,,,,Lab X,exams/labs/2026-01-10_lab-check-up.md,\n",
            11 + i % 5,
            i % 10
        ));
    }
    fs::write(person.join("exams/labs/lab-results.csv"), csv).unwrap();
    for i in 0..100 {
        let (y, m, d) = (2001 + i / 50, 1 + (i / 28) % 12, 1 + i % 28);
        let name = format!("{y}-{m:02}-{d:02}_consulta-{i}.md");
        fs::write(
            person.join("visits").join(&name),
            format!("---\ntype: visit\ndate: {y}-{m:02}-{d:02}\ntitle: Consulta {i}\n---\n\n# Consulta\n\nTexto.\n"),
        )
        .unwrap();
    }
    dashboard::load_person(&t.0, "ana", "2026-08-01").unwrap();
    let runs = 10;
    let start = Instant::now();
    for _ in 0..runs {
        dashboard::load_person(&t.0, "ana", "2026-08-01").unwrap();
    }
    let avg = start.elapsed() / runs;
    println!("full person reload: {avg:?} (average of {runs})");
    assert!(avg < Duration::from_millis(200), "reload took {avg:?}");
}
