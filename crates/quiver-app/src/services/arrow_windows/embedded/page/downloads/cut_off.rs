use super::PageDownloads;

pub(in super::super) struct CutOff(pub PageDownloads);

impl Drop for CutOff {
    fn drop(&mut self) {
        self.0.close();
        self.0.cut_off();
        self.0.is_gone();
    }
}
