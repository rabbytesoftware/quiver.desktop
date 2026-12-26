use super::*;

fn said(source: &str) -> Option<String> {
    let pieces = pieces_with_code(source)?;
    let marked = pieces.iter().map(|piece| {
        let style = &piece.style;
        let marks = [
            (style.is_bold, "b"),
            (style.is_italic, "i"),
            (style.is_code, "c"),
        ];
        let marks: String = marks
            .iter()
            .filter(|(is_on, _)| *is_on)
            .map(|(_, mark)| *mark)
            .collect();
        let link = style.link.as_deref().unwrap_or_default();
        format!("{marks}[{}]{link}", piece.text)
    });
    Some(marked.collect())
}

#[test]
fn a_line_is_read_piece_by_piece() {
    for (source, expected) in [
        ("set `MOTD` first", "[set ]c[MOTD][ first]"),
        ("`` a`b `` and ` `", "c[a`b][ and ]c[ ]"),
        ("**bold `x`** end", "b[bold ]bc[x][ end]"),
        ("*a* **b** `c`.", "i[a][ ]b[b][ ]c[c][.]"),
        ("(**`x`**)", "[(]bc[x][)]"),
        ("  `x` y  ", "c[x][ y]"),
        ("`a_*b` and *c*", "c[a_*b][ and ]i[c]"),
        ("größe `ü` — ok", "[größe ]c[ü][ — ok]"),
        (
            "[the `x` guide](https://a.b/c_d) `y`",
            "[the ]https://a.b/c_dc[x]https://a.b/c_d[ guide]https://a.b/c_d[ ]c[y]",
        ),
        ("**see [a](b)** `x`", "b[see ]b[a]b[ ]c[x]"),
    ] {
        assert_eq!(said(source).as_deref(), Some(expected), "{source}");
    }
}

#[test]
fn what_is_not_read_here_is_left_to_the_markdown_element() {
    for source in [
        "no code",
        "![picture](a.png) `x`",
        "<b>`x`</b>",
        "`x` [guide][1]",
        "`x` [a](b \"title\")",
        "`x` [a](b_(c))",
        "`x` [*a*](b)",
        "`x` [a [b](u) c](v)",
        "a [ b `x`",
        "`x` &amp; y",
        "`x` or a@b.c",
        "`x` www.a.b",
        "`x` https://a.b",
        "`x` snake_case",
        "`x` ~~a~~",
        r"`x` \*a",
        "`x`\ny",
        "\t`x`",
        "[a](b\tc) `x`",
        "one ` alone ``x``",
        "2 * 3 `x`",
        "`x` (*nix) and (*BSD)",
        "`x` a*b*",
        "`x` ***a***",
        "`x` **a b*",
        "`x` *a **b*",
        "`x` **a *b* c**",
        "`x` *[a](u) [b* c](v)",
    ] {
        assert_eq!(said(source), None, "{source}");
    }
}
