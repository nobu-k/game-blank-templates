use std::path::Path;

use codebreaker::{SOLUTION, steps::steps};

#[test]
fn every_check_passes_on_the_solution() {
    kit::checks::assert_all_pass(&steps(), SOLUTION);
}

#[test]
fn every_step_has_a_file_for_learners() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../learn/codebreaker/src");
    for step in steps() {
        assert!(folder.join(step.file).exists(), "missing {}", step.file);
    }
    assert_eq!(steps().len(), 10);
}
