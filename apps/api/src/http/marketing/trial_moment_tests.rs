use super::*;

const RULES: CreditRules = CreditRules {
    post: 74,
    video: 297,
    carousel: 74,
    article: 148,
    email: 12,
    look: 12,
    trial_days: 14,
    trial_credits: 230,
};

fn list_moments(hours: i64) -> Vec<TrialMoment> {
    let start = DateTime::UNIX_EPOCH;
    let ends_at = start + Duration::days(RULES.trial_days);
    let now = start + Duration::hours(hours);
    let mut moments = TrialMoment::ALL.to_vec();
    moments.retain(|moment| {
        let (from, until) = moment.build_span(&RULES, now);
        ends_at > from && ends_at <= until
    });
    moments
}

#[test]
fn find_moments_of_trial() {
    let end = RULES.trial_days * 24;
    for (hours, wanted) in [
        (23, None),
        (24, Some(TrialMoment::FirstDay)),
        (27, Some(TrialMoment::FirstDay)),
        (28, None),
        (end - 89, None),
        (end - 88, Some(TrialMoment::BeforeEnd)),
        (end - 24, None),
        (end - 1, None),
        (end, Some(TrialMoment::AfterEnd)),
        (end + 47, Some(TrialMoment::AfterEnd)),
        (end + 48, None),
    ] {
        let wanted: Vec<TrialMoment> = wanted.into_iter().collect();
        assert_eq!(list_moments(hours), wanted, "{hours}");
    }
}
