use std::io::Write;
use std::process::{Command, Stdio};

use crate::support::screen::Rect;

const PURE_WHITE: &str = "97%";

pub struct Ink {
    pub width: u32,
    pub height: u32,
}

impl Ink {
    pub fn of_the_white_in(
        picture: &[u8],
        place: Rect,
    ) -> Self {
        let crop = format!("{}x{}+{}+{}", place.width, place.height, place.x, place.y);
        let mut convert = Command::new("convert")
            .args(["png:-", "-crop", &crop, "+repage"])
            .args(["-channel", "RGB", "-separate", "-evaluate-sequence", "Min"])
            .args([
                "-threshold",
                PURE_WHITE,
                "-trim",
                "-format",
                "%w %h",
                "info:",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("run convert");
        let mut stdin = convert.stdin.take().expect("its input");
        stdin.write_all(picture).expect("hand it the picture");
        drop(stdin);
        let said = convert.wait_with_output().expect("what it says");
        let said = String::from_utf8_lossy(&said.stdout).into_owned();
        let mut sides = said.split_whitespace().filter_map(|side| side.parse().ok());
        match (sides.next(), sides.next()) {
            (Some(width), Some(height)) => Self { width, height },
            _ => panic!("no white in {crop}: {said}"),
        }
    }
}
