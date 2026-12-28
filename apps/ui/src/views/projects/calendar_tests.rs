use super::*;

const TODAY: Day = Day {
    year: 2026,
    month: 12,
    date: 30,
};

#[test]
fn hide_weeks_before_today() {
    let dates = |month| {
        let days = list_open_weeks(month, TODAY);
        days.iter().map(|day| day.date).collect::<Vec<u32>>()
    };
    assert_eq!(dates(TODAY), [28, 29, 30, 31]);
    assert_eq!(dates(move_month(TODAY, true)).len(), 31);
}
