use gpui::actions;

actions!(
    quiver,
    [
        Quit,
        HideApp,
        HideOthers,
        ShowAll,
        Minimize,
        CloseWindow,
        GoBack,
        GoForward,
        OpenSettings,
        ToggleConsole,
        ReloadPage,
        Cut,
        Copy,
        Paste,
        SelectAll,
    ]
);
