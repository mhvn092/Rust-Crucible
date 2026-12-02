use ex04_structs_enums_pattern_matching::*;

#[test]
fn test_bot_and_matching() {
    let mut bot = Bot::new();
    bot.apply(Command::Batch(vec![
        Command::Move { x: 3, y: -4 },
        Command::Echo("hello".into()),
        Command::Quit,
        Command::Echo("ignored".into()),
    ]));
    assert!(bot.halted);
    assert_eq!((bot.x, bot.y), (3, -4));
    assert_eq!(bot.logs, vec!["hello"]);

    assert_eq!(
        first_nonzero_move_manhattan(&[
            Command::Move { x: 0, y: 0 },
            Command::Echo("x".into()),
            Command::Move { x: -3, y: 4 },
        ]),
        Some(7)
    );
}
