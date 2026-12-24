use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSNotificationName};

#[derive(Debug)]
pub(super) struct Observer {
    center: Retained<NSNotificationCenter>,
    token: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Observer {
    pub fn of(
        name: &NSNotificationName,
        center: Retained<NSNotificationCenter>,
        act: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let act = RcBlock::new(move |_: NonNull<NSNotification>| act());
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &act)
        };
        Self { center, token }
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        let token = Retained::as_ptr(&self.token).cast::<AnyObject>();
        unsafe { self.center.removeObserver(&*token) };
    }
}
