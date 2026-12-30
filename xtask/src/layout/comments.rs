use super::language::Language;
use super::markup_comments::markup_comments;
use super::rust_code::{code_like_c, rust_code};
use super::script_comments::script_comments;
use super::script_syntax::ScriptSyntax;

pub(super) fn lines_with_comments(
    language: Language,
    text: &str,
) -> Vec<usize> {
    match language {
        Language::Rust => rust_code(text).comments,
        Language::LikeC => code_like_c(text).comments,
        Language::Python => script_comments(text, &ScriptSyntax::PYTHON),
        Language::Shell => script_comments(text, &ScriptSyntax::SHELL),
        Language::Nsis => script_comments(text, &ScriptSyntax::NSIS),
        Language::PowerShell => script_comments(text, &ScriptSyntax::POWER_SHELL),
        Language::Markup => markup_comments(text),
    }
}
