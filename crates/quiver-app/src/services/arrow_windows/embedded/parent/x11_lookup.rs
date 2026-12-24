use std::ffi::{c_long, c_uchar, c_ulong};
use std::os::raw::c_int;

use x11_dl::xlib::{self, Xlib};

const MAX_DEPTH: u8 = 4;

struct Server {
    xlib: Xlib,
    display: *mut xlib::Display,
    pid_atom: c_ulong,
}

impl Server {
    fn open() -> Option<Self> {
        let xlib = Xlib::open().ok()?;
        let (display, pid_atom) = unsafe {
            let display = (xlib.XOpenDisplay)(std::ptr::null());
            if display.is_null() {
                return None;
            }
            let atom = (xlib.XInternAtom)(display, c"_NET_WM_PID".as_ptr(), xlib::True);
            (display, atom)
        };
        Some(Self {
            xlib,
            display,
            pid_atom,
        })
    }

    fn collect(
        &self,
        window: c_ulong,
        pid: u32,
        depth: u8,
        found: &mut Vec<c_ulong>,
    ) {
        if depth > 0 && self.owner(window) == Some(pid) {
            found.push(window);
        }
        if depth >= MAX_DEPTH {
            return;
        }
        for child in self.children(window) {
            self.collect(child, pid, depth + 1, found);
        }
    }

    fn of_process(
        &self,
        pid: u32,
    ) -> Vec<c_ulong> {
        let root = unsafe { (self.xlib.XDefaultRootWindow)(self.display) };
        let mut found = Vec::new();
        self.collect(root, pid, 0, &mut found);
        found
    }

    fn area(
        &self,
        window: c_ulong,
    ) -> Option<u64> {
        unsafe {
            let mut attributes: xlib::XWindowAttributes = std::mem::zeroed();
            ((self.xlib.XGetWindowAttributes)(self.display, window, &mut attributes) != 0)
                .then(|| u64::try_from(attributes.width * attributes.height).unwrap_or(0))
        }
    }

    fn children(
        &self,
        window: c_ulong,
    ) -> Vec<c_ulong> {
        let (mut root, mut parent) = (0, 0);
        let mut list: *mut c_ulong = std::ptr::null_mut();
        let mut count = 0;
        unsafe {
            if (self.xlib.XQueryTree)(
                self.display,
                window,
                &mut root,
                &mut parent,
                &mut list,
                &mut count,
            ) == 0
                || list.is_null()
            {
                return Vec::new();
            }
            let found = std::slice::from_raw_parts(list, count as usize).to_vec();
            (self.xlib.XFree)(list.cast());
            found
        }
    }

    fn owner(
        &self,
        window: c_ulong,
    ) -> Option<u32> {
        let mut kind: c_ulong = 0;
        let mut format: c_int = 0;
        let (mut items, mut after): (c_ulong, c_ulong) = (0, 0);
        let mut data: *mut c_uchar = std::ptr::null_mut();
        unsafe {
            let status = (self.xlib.XGetWindowProperty)(
                self.display,
                window,
                self.pid_atom,
                0,
                1,
                xlib::False,
                xlib::XA_CARDINAL,
                &mut kind,
                &mut format,
                &mut items,
                &mut after,
                &mut data,
            );
            if status != 0 || data.is_null() {
                return None;
            }
            let pid = (items == 1 && format == 32).then(|| *data.cast::<c_long>() as u32);
            (self.xlib.XFree)(data.cast());
            pid
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        unsafe {
            (self.xlib.XCloseDisplay)(self.display);
        }
    }
}

pub fn of_this_process() -> Vec<c_ulong> {
    Server::open()
        .filter(|server| server.pid_atom != 0)
        .map(|server| server.of_process(std::process::id()))
        .unwrap_or_default()
}

pub fn biggest_except(known: &[c_ulong]) -> Option<c_ulong> {
    let server = Server::open().filter(|server| server.pid_atom != 0)?;
    server
        .of_process(std::process::id())
        .into_iter()
        .filter(|window| !known.contains(window))
        .max_by_key(|window| server.area(*window))
}
