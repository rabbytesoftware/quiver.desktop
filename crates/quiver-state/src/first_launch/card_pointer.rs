#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardPointer {
    Away,
    OnCard,
    OnInstallButton,
    Dragging,
    DraggingOverSidebar,
}
