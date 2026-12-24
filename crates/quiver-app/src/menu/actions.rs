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
        ReloadPage,
        Cut,
        Copy,
        Paste,
        SelectAll,
    ]
);
