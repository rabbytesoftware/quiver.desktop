use std::path::PathBuf;

use crate::support::events::wait::SHORT;
use crate::support::home::Home;

const OPENED: &str = "opened";
const REMEMBER: &str = "#!/bin/sh\necho \"$1\" >>\"$HOME/opened\"\n";

pub struct Browser<'a> {
    home: &'a Home,
}

impl<'a> Browser<'a> {
    pub fn standing_in(home: &'a Home) -> Self {
        home.stand_in("xdg-open", REMEMBER);
        Self { home }
    }

    pub async fn wait_opened(&self) -> Vec<String> {
        self.home
            .until("the browser to be opened", SHORT, || async {
                Some(self.opened()).filter(|opened| !opened.is_empty())
            })
            .await
    }

    fn opened(&self) -> Vec<String> {
        let list: PathBuf = self.home.root.join(OPENED);
        let list = std::fs::read_to_string(list).unwrap_or_default();
        list.lines().map(String::from).collect()
    }
}
