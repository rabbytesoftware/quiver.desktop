use gpui::actions;

actions!(
    quiver,
    [
        Quit,
        ShowAbout,
        HideApp,
        HideOthers,
        ShowAll,
        Minimize,
        CloseWindow,
        GoBack,
        GoForward,
        OpenSettings,
        ToggleConsole,
        FocusNext,
        FocusPrevious,
        FocusPage,
        ReloadPage,
        Cut,
        Copy,
        Paste,
        SelectAll,
    ]
);
