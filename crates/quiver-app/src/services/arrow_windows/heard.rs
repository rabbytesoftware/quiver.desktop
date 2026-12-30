use quiver_arrow_host::WindowToHost;

pub(super) enum Heard {
    FromPage(Option<WindowToHost>),
    Delivery(String),
}
