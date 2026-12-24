use std::rc::Rc;

#[derive(Default)]
#[must_use]
pub struct OpenAlert {
    end: Option<Box<dyn FnOnce()>>,
    come_forward: Option<Box<dyn Fn()>>,
    about: Option<Rc<()>>,
}

impl OpenAlert {
    pub fn ended_by(end: impl FnOnce() + 'static) -> Self {
        Self {
            end: Some(Box::new(end)),
            come_forward: None,
            about: None,
        }
    }

    pub fn brought_forward_by(
        mut self,
        come_forward: impl Fn() + 'static,
    ) -> Self {
        self.come_forward = Some(Box::new(come_forward));
        self
    }

    pub(super) fn about(
        mut self,
        question: Rc<()>,
    ) -> Self {
        self.about = Some(question);
        self
    }

    pub(super) fn come_forward(&self) {
        if let Some(come_forward) = &self.come_forward {
            come_forward();
        }
    }
}

impl Drop for OpenAlert {
    fn drop(&mut self) {
        if let Some(end) = self.end.take() {
            end();
        }
    }
}
