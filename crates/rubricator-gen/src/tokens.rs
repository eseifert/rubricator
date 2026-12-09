// SPDX-FileCopyrightText: 2026 Erich Seifert <dev@erichseifert.de>
// SPDX-FileCopyrightText: 2006-2025 the Pygments team
// SPDX-License-Identifier: (MIT OR Apache-2.0) AND BSD-2-Clause

//! Pygments' token types and the variants of rubricator's `Token`.

/// Pygments' name of each token type (without `Token.`) and the variant
/// of `rubricator::Token`.
const TOKENS: &[(&str, &str)] = &[
    ("Text", "Text"),
    ("Text.Whitespace", "Whitespace"),
    ("Text.Whitespace.Error", "WhitespaceError"),
    ("Escape", "Escape"),
    ("Error", "Error"),
    ("Other", "Other"),
    ("Other.Code", "OtherCode"),
    ("Other.Traceback", "OtherTraceback"),
    ("Keyword", "Keyword"),
    ("Keyword.Constant", "KeywordConstant"),
    ("Keyword.Declaration", "KeywordDeclaration"),
    ("Keyword.Namespace", "KeywordNamespace"),
    ("Keyword.Pseudo", "KeywordPseudo"),
    ("Keyword.Reserved", "KeywordReserved"),
    ("Keyword.Type", "KeywordType"),
    ("Name", "Name"),
    ("Name.Attribute", "NameAttribute"),
    ("Name.Builtin", "NameBuiltin"),
    ("Name.Builtin.Pseudo", "NameBuiltinPseudo"),
    ("Name.Class", "NameClass"),
    ("Name.Constant", "NameConstant"),
    ("Name.Decorator", "NameDecorator"),
    ("Name.Entity", "NameEntity"),
    ("Name.Exception", "NameException"),
    ("Name.Function", "NameFunction"),
    ("Name.Function.Magic", "NameFunctionMagic"),
    ("Name.Property", "NameProperty"),
    ("Name.Label", "NameLabel"),
    ("Name.Namespace", "NameNamespace"),
    ("Name.Other", "NameOther"),
    ("Name.Operator", "NameOperator"),
    ("Name.Tag", "NameTag"),
    ("Name.Variable", "NameVariable"),
    ("Name.Variable.Class", "NameVariableClass"),
    ("Name.Variable.Global", "NameVariableGlobal"),
    ("Name.Variable.Instance", "NameVariableInstance"),
    ("Name.Variable.Magic", "NameVariableMagic"),
    ("Literal", "Literal"),
    ("Literal.Date", "Date"),
    ("Literal.Scalar.Plain", "ScalarPlain"),
    ("Literal.String", "String"),
    ("Literal.String.Affix", "StringAffix"),
    ("Literal.String.Backtick", "StringBacktick"),
    ("Literal.String.Char", "StringChar"),
    ("Literal.String.Delimiter", "StringDelimiter"),
    ("Literal.String.Doc", "StringDoc"),
    ("Literal.String.Double", "StringDouble"),
    ("Literal.String.Escape", "StringEscape"),
    ("Literal.String.Heredoc", "StringHeredoc"),
    ("Literal.String.Multiline", "StringMultiline"),
    ("Literal.String.Interpol", "StringInterpol"),
    ("Literal.String.Other", "StringOther"),
    ("Literal.String.Regex", "StringRegex"),
    ("Literal.String.Single", "StringSingle"),
    ("Literal.String.Symbol", "StringSymbol"),
    ("Literal.Number", "Number"),
    ("Literal.Number.Attribute", "NumberAttribute"),
    ("Literal.Number.Bin", "NumberBin"),
    ("Literal.Number.Float", "NumberFloat"),
    ("Literal.Number.Hex", "NumberHex"),
    ("Literal.Number.Integer", "NumberInteger"),
    ("Literal.Number.Integer.Long", "NumberIntegerLong"),
    ("Literal.Number.Oct", "NumberOct"),
    ("Operator", "Operator"),
    ("Operator.Word", "OperatorWord"),
    ("Punctuation", "Punctuation"),
    ("Punctuation.Marker", "PunctuationMarker"),
    ("Punctuation.Indicator", "PunctuationIndicator"),
    ("Comment", "Comment"),
    ("Comment.Hashbang", "CommentHashbang"),
    ("Comment.Multiline", "CommentMultiline"),
    ("Comment.Preproc", "CommentPreproc"),
    ("Comment.PreprocFile", "CommentPreprocFile"),
    ("Comment.Single", "CommentSingle"),
    ("Comment.Special", "CommentSpecial"),
    ("Generic", "Generic"),
    ("Generic.Deleted", "GenericDeleted"),
    ("Generic.Emph", "GenericEmph"),
    ("Generic.Error", "GenericError"),
    ("Generic.Heading", "GenericHeading"),
    ("Generic.Inserted", "GenericInserted"),
    ("Generic.Output", "GenericOutput"),
    ("Generic.Prompt", "GenericPrompt"),
    ("Generic.Prompt.VirtualEnv", "GenericPromptVirtualEnv"),
    ("Generic.Strong", "GenericStrong"),
    ("Generic.Subheading", "GenericSubheading"),
    ("Generic.EmphStrong", "GenericEmphStrong"),
    ("Generic.Traceback", "GenericTraceback"),
];

/// The variant of `rubricator::Token` of a token type of Pygments
/// (`Literal.String.Doc`); Pygments' root type `Token` is plain text.
pub(crate) fn variant(name: &str) -> Result<&'static str, String> {
    if name == "Token" {
        return Ok("Text");
    }
    TOKENS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
        .ok_or_else(|| format!("unknown token type {name}"))
}
