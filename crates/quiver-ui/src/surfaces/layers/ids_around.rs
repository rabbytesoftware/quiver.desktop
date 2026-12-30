use gpui::{ElementId, Window};

const OWN: &str = "layer";

#[derive(Clone)]
pub(crate) struct IdsAround {
    ids: Vec<ElementId>,
}

impl IdsAround {
    pub(crate) fn here(window: &mut Window) -> Self {
        window.with_global_id(ElementId::from(OWN), |path, _| {
            let around = path.len() - 1;
            Self {
                ids: path[..around].to_vec(),
            }
        })
    }

    pub(crate) fn restore(
        &self,
        window: &mut Window,
        draw: &mut dyn FnMut(&mut Window),
    ) {
        let present = Self::here(window).ids.len();
        restore_each(self.ids.get(present..).unwrap_or_default(), window, draw);
    }
}

fn restore_each(
    missing: &[ElementId],
    window: &mut Window,
    draw: &mut dyn FnMut(&mut Window),
) {
    let Some((id, rest)) = missing.split_first() else {
        return draw(window);
    };
    window.with_element_namespace(id.clone(), |window| restore_each(rest, window, draw));
}
