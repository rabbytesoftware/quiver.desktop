use std::sync::Arc;
use std::time::Duration;

use gpui::{px, size, Entity, FocusHandle, TestAppContext, VisualTestContext};
use quiver_state::connection::FakeBackend;
use quiver_state::domain::ConnectionStatus;
use quiver_state::remote::AddressProblem;
use quiver_state::settings::{RemoteControl, SettingsTab};
use quiver_ui::{AlertAnswer, AlertRequest, AlertRole};
use tokio::sync::mpsc::unbounded_channel;

use super::testing::{app_with_lab, arrived, until, LAB};
use crate::model::{AppModel, Route};
use crate::shell::testing::tap;
use crate::shell::AppShell;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::menus::testing::{right_click, MenuInHand};
use crate::views::showing::click;
use crate::views::starting::testing::wait_for;
use crate::window::testing::rooted;

const WIDTH: f32 = 1200.0;
const HEIGHT: f32 = 900.0;
const TOAST_IS_GONE: Duration = Duration::from_secs(3);

struct OpenRemote<'a> {
    app: Entity<AppModel>,
    backend: Arc<FakeBackend>,
    menu: MenuInHand,
    alert: AlertInHand,
    cx: &'a mut VisualTestContext,
}

impl<'a> OpenRemote<'a> {
    fn new(cx: &'a mut TestAppContext) -> Self {
        let menu = cx.update(MenuInHand::install);
        let alert = cx.update(AlertInHand::install);
        cx.update(crate::menu::install);
        let (app, backend) = app_with_lab(cx);
        app.update(cx, |app, cx| {
            let tab = SettingsTab::Remote;
            app.navigate(Route::Settings { tab }, cx);
        });
        let model = app.clone();
        let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
        Self {
            app,
            backend,
            menu,
            alert,
            cx,
        }
    }

    fn press(
        &mut self,
        selector: &str,
    ) {
        click(self.cx, selector);
    }

    fn type_text(
        &mut self,
        text: &str,
    ) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    fn focused(&mut self) -> Option<FocusHandle> {
        self.cx.run_until_parked();
        self.cx.update(|window, cx| window.focused(cx))
    }

    fn has_open(
        &self,
        dialog: &str,
    ) -> bool {
        self.app
            .read_with(self.cx, |app, _| app.modals.is_open(dialog))
    }

    async fn toast(&mut self) -> String {
        wait_for(&self.app, self.cx, |app| app.toast().is_some()).await;
        self.cx.run_until_parked();
        self.app.read_with(self.cx, |app, _| {
            app.toast().map(|(_, message)| message.to_string()).unwrap()
        })
    }

    async fn address_is_checked(&mut self) {
        let dialog = self.adding();
        wait_for(&dialog, self.cx, |dialog| !dialog.form.is_checking()).await;
        self.cx.run_until_parked();
    }

    fn adding(&self) -> Entity<super::adding::Adding> {
        let view = self.app.read_with(self.cx, |app, _| {
            app.modals
                .views()
                .last()
                .cloned()
                .expect("a dialog is open")
        });
        view.downcast().expect("it asks for a host")
    }
}

#[gpui::test]
async fn a_press_goes_to_a_host(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("remote.row.lab.switch");
    arrived(&open.app, open.cx).await;
    assert_eq!(open.backend.call_count("switch_connection lab"), 1);
}

#[gpui::test]
async fn the_menu_of_a_host_goes_there_too(cx: &mut TestAppContext) {
    let open = OpenRemote::new(cx);
    right_click("remote.row.local", open.cx);
    assert_eq!(open.menu.labels(), Vec::<String>::new());
    right_click("remote.row.lab", open.cx);
    assert_eq!(open.menu.labels(), ["Switch to", "Rename…", "Remove…"]);
    open.menu.pick("Switch to", open.cx);
    arrived(&open.app, open.cx).await;
}

#[gpui::test]
fn a_host_is_removed_only_after_a_yes(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    let removals = |open: &OpenRemote| open.backend.call_count("remove_connection lab");
    open.press("remote.row.lab.remove");
    let question = AlertRequest {
        title: "Remove Home Lab?".into(),
        message: "You'll need a new pairing code to reconnect later.".into(),
        cancel: "Cancel".into(),
        go: "Remove".into(),
        role: AlertRole::Destructive,
    };
    assert_eq!(open.alert.question(), Some(question));
    open.alert.answer(AlertAnswer::Cancel, open.cx);
    assert!(open.app.read_with(open.cx, |app, _| app.toast().is_none()));
    assert_eq!(removals(&open), 0);
}

#[gpui::test]
async fn removing_the_host_in_use_comes_back_to_this_computer(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("remote.row.lab.switch");
    arrived(&open.app, open.cx).await;
    open.cx.run_until_parked();
    right_click("remote.row.lab", open.cx);
    open.menu.pick("Remove…", open.cx);
    let message = open.alert.question().unwrap().message;
    assert!(
        message.ends_with("switches you back to Local."),
        "{message}"
    );
    open.alert.answer(AlertAnswer::Go, open.cx);
    assert_eq!(open.toast().await, "Removed Home Lab");
    until(&open.app, open.cx, |crossing| {
        crossing.shown() == "local" && !crossing.is_under_way()
    })
    .await;
    assert_eq!(open.backend.call_count("remove_connection lab"), 1);
}

#[gpui::test]
async fn a_host_is_renamed(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    let rename = |open: &mut OpenRemote| {
        right_click("remote.row.lab", open.cx);
        open.menu.pick("Rename…", open.cx);
        assert!(open.has_open("remote.rename"));
    };
    rename(&mut open);
    open.press("remote.rename.cancel");
    assert!(!open.has_open("remote.rename"));
    for (name, confirm) in [("Cellar", "press"), ("Attic", "enter")] {
        rename(&mut open);
        open.cx.simulate_keystrokes("secondary-a");
        open.type_text(name);
        match confirm {
            "press" => open.press("remote.rename.save"),
            key => open.cx.simulate_keystrokes(key),
        }
        assert_eq!(open.toast().await, format!("Renamed to {name}"));
        assert!(!open.has_open("remote.rename"));
        open.cx.executor().advance_clock(TOAST_IS_GONE);
        open.cx.run_until_parked();
        let call = format!("rename_connection lab {name}");
        assert_eq!(open.backend.call_count(&call), 1);
    }
}

#[gpui::test]
fn the_keyboard_is_back_where_it_was_after_either_dialog(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("settings.search");
    let before = open.focused();
    assert!(before.is_some());
    open.press("remote.add");
    assert_ne!(open.focused(), before);
    tap("escape", open.cx);
    assert!(!open.has_open("remote.adding"));
    assert_eq!(open.focused(), before);

    right_click("remote.row.lab", open.cx);
    open.menu.pick("Rename…", open.cx);
    assert_ne!(open.focused(), before);
    open.press("remote.rename.cancel");
    assert!(!open.has_open("remote.rename"));
    assert_eq!(open.focused(), before);
}

#[gpui::test]
async fn a_host_is_added_with_presses(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("remote.add");
    open.press("remote.add.cancel");
    assert!(!open.has_open("remote.adding"));
    open.press("remote.add");
    open.press("remote.add.name");
    open.type_text("Cellar");
    open.press("remote.add.url");
    open.type_text("http://cellar:7420");
    open.press("remote.add.continue");
    open.address_is_checked().await;
    open.press("remote.add.back");
    open.press("remote.add.continue");
    open.address_is_checked().await;
    open.press("remote.add.code");
    open.type_text("481920");
    open.press("remote.add.submit");
    assert_eq!(open.toast().await, "Added Cellar");
    assert!(!open.has_open("remote.adding"));
    let call = "add_connection Cellar http://cellar:7420 481920";
    assert_eq!(open.backend.call_count(call), 1);
}

#[gpui::test]
async fn a_host_is_added_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("remote.add");
    open.type_text("Cellar");
    tap("tab", open.cx);
    open.type_text("http://cellar:7420");
    open.cx.simulate_keystrokes("enter");
    open.address_is_checked().await;
    open.type_text("48a1-92");
    open.cx.simulate_keystrokes("enter");
    assert!(open.has_open("remote.adding"), "the code isn't complete");
    open.type_text("07");
    open.cx.simulate_keystrokes("enter");
    assert_eq!(open.toast().await, "Added Cellar");
    let call = "add_connection Cellar http://cellar:7420 481920";
    assert_eq!(open.backend.call_count(call), 1);
}

#[gpui::test]
async fn another_address_empties_the_code(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.press("remote.add");
    open.type_text("Cellar");
    open.press("remote.add.url");
    open.type_text("http://cellar:7420");
    open.press("remote.add.continue");
    open.address_is_checked().await;
    open.type_text("481920");
    open.press("remote.add.back");
    open.press("remote.add.url");
    open.type_text("0");
    let dialog = open.adding();
    let code = dialog.read_with(open.cx, |dialog, cx| dialog.code_shown(cx));
    assert_eq!(code, "");
}

#[gpui::test]
async fn an_address_that_refuses_keeps_the_dialog_open(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    open.backend.refuse_the_certificate_of("cellar");
    open.press("remote.add");
    open.type_text("Cellar");
    tap("tab", open.cx);
    open.type_text("https://cellar");
    open.cx.simulate_keystrokes("enter");
    open.address_is_checked().await;
    let problem = open
        .adding()
        .read_with(open.cx, |dialog, _| dialog.form.problem.clone());
    let host = "cellar".into();
    assert_eq!(problem, Some(AddressProblem::Certificate { host }));
}

#[gpui::test]
fn the_switch_shows_and_hides_the_connections(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    for wanted in [RemoteControl::Off, RemoteControl::On] {
        open.press("remote.control");
        let is_on = open.app.read_with(open.cx, |app, _| app.remote_control);
        assert_eq!(is_on, wanted);
    }
}

#[gpui::test]
async fn a_lost_host_can_be_tried_again_from_its_row(cx: &mut TestAppContext) {
    let mut open = OpenRemote::new(cx);
    let (tell, mut asked) = unbounded_channel();
    open.backend.answer_switches_with(move |host| {
        tell.send(host).unwrap();
        async { Ok(()) }
    });
    open.app.read_with(open.cx, |app, _| {
        let hosts = &app.services.connections;
        hosts.set_from_event(hosts.snapshot().connections, LAB);
        let status = &app.services.status;
        status.set_status(ConnectionStatus::Disconnected);
    });
    until(&open.app, open.cx, |crossing| crossing.shown() == LAB).await;
    open.cx.run_until_parked();
    open.press("remote.row.lab.switch");
    assert_eq!(asked.recv().await.as_deref(), Some(LAB));
}
