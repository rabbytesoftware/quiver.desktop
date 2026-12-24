use std::process::Command;

use super::rect::Rect;

const PAGE_AT_LEAST: i32 = 50;

pub struct TreeLine<'a> {
    pub depth: usize,
    pub id: &'a str,
    pub title: Option<&'a str>,
    pub rect: Rect,
}

impl<'a> TreeLine<'a> {
    pub fn parse(line: &'a str) -> Option<Self> {
        let (id, rest) = line.trim().split_once(' ')?;
        if !id.starts_with("0x") {
            return None;
        }
        let mut geometry = rest.split_whitespace().rev();
        let (place, size) = (geometry.next()?, geometry.next()?);
        Some(Self {
            depth: line.len() - line.trim_start().len(),
            id,
            title: rest.trim_start().strip_prefix('"').and_then(|rest| {
                let (title, _) = rest.split_once('"')?;
                Some(title)
            }),
            rect: Rect::parse(size, place)?,
        })
    }

    pub fn can_be_a_page(&self) -> bool {
        self.rect.width >= PAGE_AT_LEAST && self.rect.height >= PAGE_AT_LEAST
    }

    pub fn is_viewable(&self) -> bool {
        Command::new("xwininfo")
            .args(["-id", self.id])
            .output()
            .is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("IsViewable"))
    }
}
