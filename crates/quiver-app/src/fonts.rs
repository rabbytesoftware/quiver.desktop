use std::borrow::Cow;

use gpui::App;

const FILES: [&[u8]; 11] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/Inter-ExtraBold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-SemiBold.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-Medium.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf"),
    include_bytes!("../assets/fonts/SpaceGrotesk-Bold.ttf"),
];

pub fn load(cx: &mut App) {
    quiver_ui::load_fonts(cx, FILES.iter().map(|f| Cow::Borrowed(*f)).collect());
}
