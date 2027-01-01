use paperside_ui::date::Date;

#[test]
fn is_read_and_written_the_same() {
    for (text, weekday, days) in
        [("20270101", 4, 31), ("20240229", 3, 29), ("21000228", 6, 28), ("20001231", 6, 31), ("20260930", 2, 30)]
    {
        let date = Date::parse(text).unwrap();
        assert_eq!((date.text().as_str(), date.weekday(), date.days()), (text, weekday, days));
    }
    assert_eq!(Date::parse("20270131-203000").unwrap().day, 31);
    for text in ["", "2027013", "20270132", "20271301", "20270229", "2027-1-1", "20270100", "x0270101", "+2027011"] {
        assert_eq!(Date::parse(text), None, "{text}");
    }
}

#[test]
fn months_follow_each_other() {
    let (december, january) = (Date::parse("20261231").unwrap(), Date::parse("20270101").unwrap());
    assert_eq!((december.turn(true), january.turn(false).text().as_str()), (january, "20261201"));
    assert_eq!((december.month_name(), january.month_name()), ("December", "January"));
    let mut day = Date { day: 1, ..january };
    let mut weekday = day.weekday();
    for _ in 0..60 {
        let next = day.turn(true);
        weekday = (weekday + day.days()) % 7;
        assert_eq!(next.weekday(), weekday, "{next:?}");
        day = next;
    }
}
