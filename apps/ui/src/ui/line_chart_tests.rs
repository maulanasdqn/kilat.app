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
        list_chart_points(&[77, 77], &build_box()),
        vec![(0.0, 25.0), (100.0, 25.0)]
    );
}

#[test]
fn build_single_point_chart() {
    assert_eq!(list_chart_points(&[33], &build_box()), vec![(0.0, 25.0)]);
}

#[test]
fn build_scale_whole_steps() {
    let list_lines = |values: &[i64]| ChartScale::build(values).list_lines();
    assert_eq!(list_lines(&[5, 8]), [8, 4, 0]);
    assert_eq!(list_lines(&[2, 3, 3]), [4, 2, 0]);
    assert_eq!(list_lines(&[0, 0]), [2, 1, 0]);
    assert_eq!(list_lines(&[179, 182]), [183, 181, 179]);
    assert_eq!(list_lines(&[182, 182]), [183, 182, 181]);
}

#[test]
fn build_line_repeats_single() {
    assert_eq!(build_line_values(&[4]), vec![4, 4]);
}
