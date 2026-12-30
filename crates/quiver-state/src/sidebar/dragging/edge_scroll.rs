const EDGE_BAND: f32 = 36.0;
const EDGE_SPEED_MAX: f32 = 14.0;
const EDGE_SPEED_MIN: f32 = 1.0;

fn edge_speed(distance: f32) -> f32 {
    if distance >= EDGE_BAND {
        return 0.0;
    }
    let depth = (1.0 - distance / EDGE_BAND).min(1.0);
    (depth * EDGE_SPEED_MAX).round().max(EDGE_SPEED_MIN)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeScroll {
    pub top: f32,
    pub bottom: f32,
}

impl EdgeScroll {
    pub fn pull(
        self,
        y: f32,
    ) -> f32 {
        let up = edge_speed(y - self.top);
        if up > 0.0 {
            return -up;
        }
        edge_speed(self.bottom - y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pull_grows_towards_the_nearer_edge() {
        let list = EdgeScroll {
            top: 0.0,
            bottom: 100.0,
        };
        let pulls = [-20.0, 0.0, 18.0, 35.9, 36.0, 64.0, 82.0, 100.0, 125.0].map(|y| list.pull(y));
        assert_eq!(pulls, [-14.0, -14.0, -7.0, -1.0, 0.0, 0.0, 7.0, 14.0, 14.0]);
    }
}
