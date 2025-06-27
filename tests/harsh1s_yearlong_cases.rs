#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearlongCase {
    pub date: &'static str,
    pub seed: u32,
}

pub const CASES: &[YearlongCase] = &[
    YearlongCase { date: "2025-06-06", seed: 104005 },
    YearlongCase { date: "2025-06-09", seed: 529449 },
    YearlongCase { date: "2025-06-27", seed: 889748 },
];

pub const fn case_count() -> usize {
    CASES.len()
}
