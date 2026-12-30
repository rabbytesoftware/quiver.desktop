use quiver_state::sidebar::RowLine;
use quiver_ui::RowNote;

use super::hosted::hosted;

pub fn row_note(line: RowLine) -> RowNote {
    match line {
        RowLine::Address(address) => hosted(&address).into(),
        RowLine::Words(words) => words.into(),
        RowLine::Share { fraction, percent } => RowNote::Share {
            fraction,
            percent: percent.into(),
        },
    }
}
