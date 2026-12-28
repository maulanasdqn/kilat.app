use super::*;

const RULES: CreditRules = CreditRules {
    post: 74,
    video: 297,
    carousel: 74,
    article: 148,
    email: 12,
    look: 12,
    trial_days: 14,
    trial_credits: 500,
};

fn build_book(rows: &[(WorkKind, UseState, i64)], now: DateTime<Utc>) -> CreditBook {
    let period = RULES.build_trial(now);
    let uses = rows.iter().map(|(work, state, minutes)| CreditUse {
        state: *state,
        ..period.build_use(
            (*work, RULES.get_price(*work)),
            now + Duration::minutes(*minutes),
        )
    });
    CreditBook {
        uses: uses.collect(),
        period: period.clone(),
    }
}

#[test]
fn start_trial_with_credits() {
    let now = Utc::now();
    let period = RULES.build_trial(now);
    assert_eq!(period.plan, PlanKind::Trial);
    assert_eq!(period.ends_at - now, Duration::days(14));
    assert!(!period.is_over(now));
    assert!(period.is_over(now + Duration::days(14)));
}

#[test]
fn count_open_and_used() {
    let now = Utc::now();
    let rows = [
        (WorkKind::Post, UseState::Used, -30),
        (WorkKind::Post, UseState::Held, 3),
        (WorkKind::Post, UseState::Held, -1),
        (WorkKind::Post, UseState::Returned, 3),
        (WorkKind::Video, UseState::Used, -5),
    ];
    let book = build_book(&rows, now);
    assert_eq!(book.count_left(now), 500 - 74 - 74 - 297);
    let build = |work, count, credits| WorkCredits {
        work,
        count,
        credits,
    };
    let expected = vec![
        build(WorkKind::Post, 2, 148),
        build(WorkKind::Video, 1, 297),
    ];
    assert_eq!(book.list_work(now), expected);
}

#[test]
fn stop_at_zero_credits() {
    let now = Utc::now();
    let book = build_book(&[(WorkKind::Video, UseState::Used, 0); 2], now);
    assert_eq!(book.count_left(now), 0);
}
