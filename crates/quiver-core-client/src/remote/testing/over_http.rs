pub(super) enum OverHttp {
    Nothing,
    Serves,
    RedirectsAllBut(&'static [&'static str]),
}
