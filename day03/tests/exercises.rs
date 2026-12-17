use day03::{count_positive, doubled, first_last};

#[test]
fn exercise_count_positive() {
    assert_eq!(count_positive(&[-1, 0, 2, 3]), 2);
    assert_eq!(count_positive(&[]), 0);
    assert_eq!(count_positive(&[-5, -1]), 0);
}

#[test]
fn exercise_first_last() {
    assert_eq!(first_last(&[9, 8, 7]), Some((9, 7)));
    assert_eq!(first_last(&[]), None);
    assert_eq!(first_last(&[5]), Some((5, 5)));
}

#[test]
fn exercise_doubled() {
    assert_eq!(doubled(&[1, -2, 3]), vec![2, -4, 6]);
    assert_eq!(doubled(&[]), Vec::<i32>::new());
    assert_eq!(doubled(&[0]), vec![0]);
}
