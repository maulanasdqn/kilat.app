use super::*;

fn build_box() -> ChartBox {
    ChartBox {
        width: 100.0,
        height: 50.0,
        padding: 0.0,
    }
}

#[test]
fn chart_points_span_the_box() {
    assert_eq!(
        build_chart_points(&[0, 10], &build_box()),
        "0.0,50.0 100.0,0.0"
    );
}

#[test]
fn flat_chart_sits_in_the_middle() {
    assert_eq!(
        build_chart_points(&[7, 7], &build_box()),
        "0.0,25.0 100.0,25.0"
    );
}

#[test]
fn single_point_chart_is_valid() {
    assert_eq!(build_chart_points(&[3], &build_box()), "0.0,25.0");
}

#[test]
fn single_value_becomes_a_flat_line() {
    assert_eq!(build_line_values(&[4]), vec![4, 4]);
}
