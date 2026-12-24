use super::*;

#[test]
fn clear_empties_the_buffer_without_asking_the_daemon() {
    let mut rig = live();
    rig.submit("list");
    rig.submit("clear");
    assert!(rig.c.state.entries.is_empty());
    assert_eq!(rig.execs.len(), 1);
    assert_eq!(rig.c.state.history, ["list", "clear"]);
}

#[test]
fn help_lists_the_daemons_own_table_not_a_list_of_its_own() {
    let mut rig = live();
    rig.submit("help");
    assert_eq!(rig.execs.len(), 0);
    assert_eq!(
        rig.texts(),
        [
            "$ help",
            "install <namespace>  install an arrow",
            "list                 list arrows"
        ]
    );
}

#[test]
fn help_fetches_the_table_when_it_was_not_loaded() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    rig.submit("help");
    assert_eq!(rig.commands_asked, 1);
    let (epoch, read) = (rig.c.epoch, rig.read);
    rig.c.on_help(epoch, read, Some(table()));
    assert_eq!(rig.texts().len(), 3);
}

#[test]
fn the_help_of_an_older_reading_is_told_and_the_newer_list_stays() {
    let older = vec![ConsoleCommand {
        path: vec!["old".into()],
        short: "an old one".into(),
        usage: "old".into(),
    }];
    let mut rig = Rig::default();
    rig.sync("local", true);
    rig.submit("help");
    let (epoch, read) = (rig.c.epoch, rig.read);
    rig.sync("local", false);
    rig.sync("local", true);
    rig.learn(supported());
    rig.c.on_help(epoch, read, Some(older));
    assert_eq!(rig.texts(), ["$ help", "old  an old one"]);
    assert_eq!(rig.c.state.commands, table());
}

#[test]
fn help_says_so_when_the_table_cannot_be_had() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    rig.submit("help");
    let (epoch, read) = (rig.c.epoch, rig.read);
    rig.c.on_help(epoch, read, None);
    assert_eq!(
        rig.texts().last().map(String::as_str),
        Some("HelpUnavailable")
    );
}

#[test]
fn help_with_an_argument_goes_to_the_daemon_only_a_bare_help_is_ours() {
    let mut rig = live();
    rig.submit("help install");
    assert_eq!(rig.execs.len(), 1);
}

#[test]
fn a_core_without_a_console_is_given_no_line() {
    let mut rig = Rig::default();
    rig.sync("local", true);
    rig.learn(legacy());
    for line in ["list", "help", "clear", " "] {
        assert_eq!(rig.c.submit(line, 0), None, "{line}");
    }
    assert_eq!((rig.texts(), rig.c.state.history.len()), (vec![], 0));
}
