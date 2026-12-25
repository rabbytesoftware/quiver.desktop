use super::*;

fn said(source: &str) -> Option<String> {
    let pieces = pieces_with_code(source)?;
    let marked = pieces.iter().map(|piece| {
        let style = &piece.style;
        let marks = [
            (style.is_bold, "b"),
            (style.is_italic, "i"),
            (style.is_struck, "s"),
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
        (
            "*a* __b__ ***c*** ~~d~~ `e`",
            "i[a][ ]b[b][ ]bi[c][ ]s[d][ ]c[e]",
        ),
        ("**a *b* `c`**", "b[a ]bi[b]b[ ]bc[c]"),
        (
            "Works on (*nix) and (*BSD) with `sh`",
            "[Works on (*nix) and (*BSD) with ]c[sh]",
        ),
        (
            "Needs (~5GB) or (~6GB) in `/data`",
            "[Needs (~5GB) or (~6GB) in ]c[/data]",
        ),
        ("`x` ~~~y~~~", "c[x][ ~~~y~~~]"),
        ("  `x` y", "c[x][ y]"),
        ("snake_case_name `x`", "[snake_case_name ]c[x]"),
        ("2 * 3 `x`", "[2 * 3 ]c[x]"),
        ("`a*b` and *c*", "c[a*b][ and ]i[c]"),
        (r"\*not\* `x\`", r"[*not* ]c[x\]"),
        (
            "[the `x` guide](https://a.b/c_(d)) `y`",
            "[the ]https://a.b/c_(d)c[x]https://a.b/c_(d)[ guide]https://a.b/c_(d)[ ]c[y]",
        ),
        (
            "see https://a.b/c_d. `x`",
            "[see ][https://a.b/c_d]https://a.b/c_d[. ]c[x]",
        ),
        ("a [ b `x`", "[a [ b ]c[x]"),
        ("größe `ü` — ok", "[größe ]c[ü][ — ok]"),
        ("one ` alone `x`", "[one ]c[alone][x`]"),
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
        "`x` &amp; y",
        "`x` or a@b.c",
        "`x` www.a.b",
        "`x` [a](b \"title\")",
        "`x` **a b*",
        "`x`\ny",
        "`c` *a *b*",
        "`x` *a **b*",
        "`c` *[a](u) [b* c](v)",
        "`c` *a] b*",
        "(*(**c d`x`**b*",
        "`c` (https://en.wikipedia.org/wiki/A_(b))",
        "`c` https://a.b/c\"",
        "`c` xhttps://a.b",
        "`c` HTTPS://A.B",
        "`x` [a [b](u) c](v)",
    ] {
        assert_eq!(said(source), None, "{source}");
    }
}
