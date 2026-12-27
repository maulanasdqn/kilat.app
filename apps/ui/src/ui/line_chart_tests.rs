use super::*;

fn build_box() -> ChartBox {
    ChartBox {
        width: 100.0,
        height: 50.0,
        padding: 0.0,
    }
}

#[test]
fn build_points_span_box() {
    assert_eq!(
        list_chart_points(&[0, 10], &build_box()),
        vec![(0.0, 50.0), (100.0, 0.0)]
    );
}

#[test]
fn build_flat_chart_centered() {
    assert_eq!(
        list_chart_points(&[7, 7], &build_box()),
        vec![(0.0, 25.0), (100.0, 25.0)]
    );
}

#[test]
fn build_single_point_chart() {
    assert_eq!(list_chart_points(&[3], &build_box()), vec![(0.0, 25.0)]);
}

#[test]
fn build_line_repeats_single() {
    assert_eq!(build_line_values(&[4]), vec![4, 4]);
}
