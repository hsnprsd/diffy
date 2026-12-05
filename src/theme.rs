use ratatui::style::Color;
use serde::Deserialize;

/// Only these built-in palettes are accepted in configuration.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    Default,
}

#[derive(Debug)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub green: Color,
    pub red: Color,
    pub add_bg: Color,
    pub del_bg: Color,
    pub hunk_bg: Color,
    pub add_word_bg: Color,
    pub del_word_bg: Color,
    pub syntax: SyntaxColors,
}

#[derive(Debug)]
pub struct SyntaxColors {
    pub attribute: Color,
    pub number: Color,
    pub comment: Color,
    pub type_color: Color,
    pub keyword: Color,
    pub function: Color,
    pub label: Color,
    pub operator: Color,
    pub punctuation: Color,
    pub string: Color,
    pub tag: Color,
}

impl Palette {
    /// Colors in the same order as highlight::CAPTURES.
    pub fn syntax_colors(&self) -> [Color; 19] {
        let s = &self.syntax;
        [
            s.attribute,
            s.number,
            s.comment,
            s.number,
            s.type_color,
            self.text,
            s.keyword,
            s.function,
            s.keyword,
            s.label,
            s.number,
            s.operator,
            s.type_color,
            s.punctuation,
            s.string,
            s.tag,
            s.type_color,
            self.text,
            s.tag,
        ]
    }
}

impl Theme {
    pub const fn palette(self) -> &'static Palette {
        match self {
            Self::Default => &DEFAULT,
        }
    }

    #[cfg(test)]
    pub const ALL: [(&'static str, Self); 1] = [("default", Self::Default)];
}

const fn rgb(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const DEFAULT: Palette = Palette {
    bg: rgb(0x000000),
    panel: rgb(0x0a0a0a),
    text: rgb(0xd4d4d4),
    muted: rgb(0x808080),
    border: rgb(0x303030),
    accent: rgb(0x7aa2f7),
    green: rgb(0x9ece6a),
    red: rgb(0xf7768e),
    add_bg: rgb(0x081c0e),
    del_bg: rgb(0x200a0c),
    hunk_bg: rgb(0x181818),
    add_word_bg: rgb(0x184620),
    del_word_bg: rgb(0x54181e),
    syntax: SyntaxColors {
        attribute: rgb(0xe5c07b),
        number: rgb(0xff9e64),
        comment: rgb(0x73829b),
        type_color: rgb(0x7dcfff),
        keyword: rgb(0xbb9af7),
        function: rgb(0x7aa2f7),
        label: rgb(0xe0af68),
        operator: rgb(0x89ddff),
        punctuation: rgb(0xa9b1d6),
        string: rgb(0x9ece6a),
        tag: rgb(0xf7768e),
    },
};
