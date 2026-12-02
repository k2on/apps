//! Insights over the demo household's month: its spending by group, the
//! most first, the month's figures, and each group's plan.

use super::*;
use crate::testing::Demo;
use ark_app::Runtime;

/// The bars are the groups that spent, the most first, their shares and
/// the month adding up. Falsified by counting a card's payment as
/// spending: the cards' group had a bar.
#[test]
fn where_the_months_money_went() {
    let mut d = Demo::<Insights>::new();
    let mut rt = Runtime::<Insights>::new();
    d.run(&mut rt, [InsightsMsg::Month { month: "2026-10".into() }]);
    let p = rt.screen(&d);
    assert!(p.spent_any, "the demo spends in October");
    assert!(p.bars.iter().all(|b| (0.0..=1.0).contains(&b.fraction)));
    assert!(p.bars.windows(2).all(|w| w[0].fraction >= w[1].fraction), "the most first");
    assert!(!p.bars.iter().any(|b| b.label == "Credit Card Payments"));
    assert_eq!(p.spent, p.groups.iter().map(|g| g.cents).sum::<i64>());
    assert_eq!(p.left, p.income + p.spent);
    assert_eq!(p.month, "October 2026");
    assert!(p.has_plans && p.plans.iter().all(|g| g.title != "Credit Card Payments"));
    assert!(p.groups.iter().all(|g| g.cents < 0 && g.share.ends_with('%')));
}
