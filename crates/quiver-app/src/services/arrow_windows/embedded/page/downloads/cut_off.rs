use super::DownloadDesk;

pub(in super::super) struct CutOff(pub DownloadDesk);

impl Drop for CutOff {
    fn drop(&mut self) {
        self.0.close();
        self.0.cut_off();
    }
}
