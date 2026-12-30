//! The program that the unit's book shows, run as a test, and the page itself.

mod first_steps {
    include!("../examples/avr_first_steps.rs");

    #[test]
    fn the_program_of_the_page_runs() {
        main();
    }
}

#[test]
fn the_page_shows_the_program() {
    let page = include_str!("../../../docs/models/avre-plus-lab-v0/src/running.md");
    let program = include_str!("../examples/avr_first_steps.rs");
    let shown = page.split("```rust,ignore\n").nth(1).expect("a program");
    let shown = shown.split("```").next().expect("its end");
    // The first line of the file is about the page.
    assert_eq!(Some(shown), program.split_once('\n').map(|(_, rest)| rest));
}
