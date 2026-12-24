use crate::color::Color;

const PIXEL: usize = 4;
const SEEN: u8 = 128;

#[derive(Debug, Clone, Copy)]
pub struct Picture<'a> {
    width: usize,
    height: usize,
    rgba: &'a [u8],
}

impl<'a> Picture<'a> {
    pub fn new(
        width: usize,
        height: usize,
        rgba: &'a [u8],
    ) -> Option<Self> {
        let holds = width > 0 && height > 0 && rgba.len() == width * height * PIXEL;
        holds.then_some(Self {
            width,
            height,
            rgba,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub(crate) fn seen(
        &self,
        x: usize,
        y: usize,
    ) -> Option<[u8; 3]> {
        let start = (y * self.width + x) * PIXEL;
        let pixel = self.rgba.get(start..start + PIXEL)?;
        (pixel[3] >= SEEN).then_some([pixel[0], pixel[1], pixel[2]])
    }

    pub(crate) fn all(&self) -> impl Iterator<Item = [u8; 3]> + '_ {
        (0..self.height).flat_map(move |y| (0..self.width).filter_map(move |x| self.seen(x, y)))
    }
}

pub(crate) fn mean(colors: impl Iterator<Item = [u8; 3]>) -> Option<Color> {
    let (sum, count) = colors.fold(([0.0_f64; 3], 0.0_f64), |(sum, count), color| {
        let [r, g, b] = color.map(f64::from);
        ([sum[0] + r, sum[1] + g, sum[2] + b], count + 1.0)
    });
    let byte = |channel: f64| (channel / count).round() as u8;
    (count > 0.0).then(|| Color::from_bytes(sum.map(byte)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_needs_every_pixel_it_claims() {
        assert!(Picture::new(2, 1, &[0; 8]).is_some());
        assert!(Picture::new(2, 1, &[0; 7]).is_none());
        assert!(Picture::new(0, 1, &[]).is_none());
    }

    #[test]
    fn a_see_through_pixel_is_not_part_of_the_picture() {
        let picture = Picture::new(2, 1, &[1, 2, 3, 255, 9, 9, 9, 0]).expect("two pixels");
        assert_eq!(picture.all().collect::<Vec<_>>(), [[1, 2, 3]]);
    }

    #[test]
    fn nothing_has_no_mean() {
        assert_eq!(mean(std::iter::empty()), None);
        let grey = mean([[0, 0, 0], [10, 20, 30]].into_iter());
        assert_eq!(grey, Some(Color::from_bytes([5, 10, 15])));
    }
}
