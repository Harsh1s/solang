#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearlongCase {
    pub date: &'static str,
    pub seed: u32,
}

pub const CASES: &[YearlongCase] = &[
    YearlongCase { date: "2025-06-06", seed: 104005 },
    YearlongCase { date: "2025-06-09", seed: 529449 },
    YearlongCase { date: "2025-06-27", seed: 889748 },
    YearlongCase { date: "2025-07-04", seed: 989829 },
    YearlongCase { date: "2025-07-13", seed: 172049 },
    YearlongCase { date: "2025-07-19", seed: 818211 },
    YearlongCase { date: "2025-07-20", seed: 720424 },
    YearlongCase { date: "2025-07-31", seed: 258779 },
    YearlongCase { date: "2025-08-03", seed: 59862 },
    YearlongCase { date: "2025-08-09", seed: 224988 },
    YearlongCase { date: "2025-08-13", seed: 413337 },
    YearlongCase { date: "2025-09-05", seed: 118717 },
    YearlongCase { date: "2025-09-06", seed: 102371 },
    YearlongCase { date: "2025-09-07", seed: 144230 },
    YearlongCase { date: "2025-09-10", seed: 246547 },
    YearlongCase { date: "2025-10-04", seed: 641111 },
    YearlongCase { date: "2025-10-07", seed: 373197 },
    YearlongCase { date: "2025-10-10", seed: 893201 },
    YearlongCase { date: "2025-10-11", seed: 770530 },
    YearlongCase { date: "2025-10-17", seed: 915168 },
    YearlongCase { date: "2025-10-26", seed: 733367 },
    YearlongCase { date: "2025-10-31", seed: 803973 },
    YearlongCase { date: "2025-11-05", seed: 790538 },
    YearlongCase { date: "2025-11-06", seed: 566846 },
    YearlongCase { date: "2025-11-10", seed: 995174 },
    YearlongCase { date: "2025-11-25", seed: 264301 },
    YearlongCase { date: "2025-12-05", seed: 519305 },
    YearlongCase { date: "2025-12-17", seed: 988049 },
    YearlongCase { date: "2025-12-20", seed: 174988 },
    YearlongCase { date: "2025-12-26", seed: 262175 },
    YearlongCase { date: "2026-01-04", seed: 116717 },
    YearlongCase { date: "2026-01-18", seed: 636267 },
    YearlongCase { date: "2026-02-02", seed: 330886 },
    YearlongCase { date: "2026-02-06", seed: 370646 },
    YearlongCase { date: "2026-02-12", seed: 837612 },
    YearlongCase { date: "2026-02-14", seed: 594671 },
    YearlongCase { date: "2026-02-15", seed: 793060 },
    YearlongCase { date: "2026-02-28", seed: 705991 },
    YearlongCase { date: "2026-03-05", seed: 178202 },
    YearlongCase { date: "2026-03-14", seed: 51696 },
    YearlongCase { date: "2026-03-22", seed: 969476 },
    YearlongCase { date: "2026-03-24", seed: 760945 },
];

pub const fn case_count() -> usize {
    CASES.len()
}
