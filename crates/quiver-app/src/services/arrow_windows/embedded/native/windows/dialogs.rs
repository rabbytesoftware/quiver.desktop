use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use quiver_platform::page_dialogs::{
    DialogAnswer, DialogPace, DialogTurn, PageDialog, PageDialogKind,
};
use quiver_platform::windows::{show_page_dialog, QuestionEnd};
use quiver_platform::PageSpeaker;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Deferral, ICoreWebView2ScriptDialogOpeningEventArgs,
    COREWEBVIEW2_SCRIPT_DIALOG_KIND, COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT,
    COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD, COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM,
};
use webview2_com::ScriptDialogOpeningEventHandler;
use windows::core::{Result, HSTRING};
use wry::{WebView, WebViewExtWindows as _};

use super::text::text;
use crate::services::arrow_windows::embedded::page::PageGate;

const THREAD: &str = "page-dialog";

type Answer = DialogAnswer<Option<String>>;

pub(super) struct Dialogs {
    speaker: PageSpeaker,
    parent: isize,
    gate: PageGate,
    pace: RefCell<DialogPace>,
    turn: Cell<DialogTurn>,
    open: RefCell<Option<Answer>>,
    end: RefCell<QuestionEnd>,
}

impl Dialogs {
    pub fn of(
        view: &WebView,
        parent: isize,
        gate: PageGate,
    ) -> Result<Rc<Self>> {
        let dialogs = Rc::new(Self {
            speaker: gate.speaker(),
            parent,
            gate,
            pace: RefCell::default(),
            turn: Cell::default(),
            open: RefCell::default(),
            end: RefCell::default(),
        });
        let asked = Rc::downgrade(&dialogs);
        let handler = ScriptDialogOpeningEventHandler::create(Box::new(move |_, args| match args
            .zip(asked.upgrade())
        {
            Some((args, dialogs)) => dialogs.hear(args),
            None => Ok(()),
        }));
        let mut token = 0;
        unsafe {
            let web = view.webview();
            web.Settings()?.SetAreDefaultScriptDialogsEnabled(false)?;
            web.add_ScriptDialogOpening(&handler, &mut token)?;
        }
        Ok(dialogs)
    }

    pub fn answer(
        &self,
        given: Option<String>,
    ) {
        let Some(answer) = self.open.take() else {
            return;
        };
        answer.give(given);
        self.pace.borrow_mut().answered(Instant::now());
        self.turn.set(self.turn.get().given_back());
    }

    pub fn end(&self) {
        self.turn.set(DialogTurn::Over);
        self.end.borrow().end();
        drop(self.open.take());
    }

    fn hear(
        &self,
        args: ICoreWebView2ScriptDialogOpeningEventArgs,
    ) -> Result<()> {
        let mut kind = COREWEBVIEW2_SCRIPT_DIALOG_KIND::default();
        unsafe { args.Kind(&mut kind) }?;
        if kind == COREWEBVIEW2_SCRIPT_DIALOG_KIND_BEFOREUNLOAD {
            return unsafe { args.Accept() };
        }
        if !self.turn.get().is_free() || !self.pace.borrow_mut().allows(Instant::now()) {
            return Ok(());
        }
        let said = text(|place| unsafe { args.Message(place) })?;
        let dialog = PageDialog::of(&self.speaker, kind_of(kind, &args)?, &said);
        let deferral = unsafe { args.GetDeferral() }?;
        self.open.replace(Some(DialogAnswer::to(move |given| {
            go_on(given, &args, &deferral)
        })));
        self.turn.set(DialogTurn::Taken);
        self.show(dialog);
        Ok(())
    }

    fn show(
        &self,
        dialog: PageDialog,
    ) {
        let end = QuestionEnd::default();
        self.end.replace(end.clone());
        let (parent, tell) = (self.parent, self.gate.tells_the_answer());
        let shown = std::thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || tell(answer_to(parent, &dialog, &end)));
        if let Err(error) = shown {
            log::warn!("a dialog of an arrow's page has no thread: {error}");
            self.answer(None);
        }
    }
}

fn answer_to(
    parent: isize,
    dialog: &PageDialog,
    end: &QuestionEnd,
) -> Option<String> {
    show_page_dialog(parent, dialog, end).unwrap_or_else(|error| {
        log::warn!("a dialog of an arrow's page isn't shown: {error}");
        None
    })
}

fn kind_of(
    kind: COREWEBVIEW2_SCRIPT_DIALOG_KIND,
    args: &ICoreWebView2ScriptDialogOpeningEventArgs,
) -> Result<PageDialogKind> {
    match kind {
        COREWEBVIEW2_SCRIPT_DIALOG_KIND_ALERT => Ok(PageDialogKind::Tell),
        COREWEBVIEW2_SCRIPT_DIALOG_KIND_CONFIRM => Ok(PageDialogKind::Confirm),
        _ => {
            let proposed = text(|place| unsafe { args.DefaultText(place) })?;
            Ok(PageDialogKind::Ask { proposed })
        }
    }
}

fn go_on(
    given: Option<String>,
    args: &ICoreWebView2ScriptDialogOpeningEventArgs,
    deferral: &ICoreWebView2Deferral,
) {
    let answered = given.map_or(Ok(()), |typed| agree(&typed, args));
    let went_on = answered.and_then(|()| unsafe { deferral.Complete() });
    if let Err(error) = went_on {
        log::warn!("an arrow's page wasn't told the answer to its dialog: {error}");
    }
}

fn agree(
    typed: &str,
    args: &ICoreWebView2ScriptDialogOpeningEventArgs,
) -> Result<()> {
    unsafe {
        args.SetResultText(&HSTRING::from(typed))?;
        args.Accept()
    }
}
