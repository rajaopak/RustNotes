use super::{table, tikz};

/// Pola garis vektor untuk tabel, geometri, dan grafik LaTeX.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathLineDash {
    Solid,
    Dashed,
    Dotted,
}

/// Representasi Token dari ekspresi LaTeX Matematika
#[derive(Clone, Debug, PartialEq)]
pub enum MathToken {
    Command(String), // e.g. "frac", "sqrt", "alpha", "sum"
    Char(char),      // e.g. 'x', '+', '=', '1'
    Superscript,     // '^'
    Subscript,       // '_'
    GroupOpen,       // '{'
    GroupClose,      // '}'
    BracketOpen,     // '['
    BracketClose,    // ']'
    ParenOpen,       // '('
    ParenClose,      // ')'
}

/// Node Pohon Sintaks Abstrak (AST) Formula Matematika, Tabel, Grafik & Geometri
#[derive(Clone, Debug, PartialEq)]
pub enum MathNode {
    Text(String),
    Symbol(char),
    Frac {
        num: Vec<MathNode>,
        den: Vec<MathNode>,
    },
    SubSup {
        base: Option<Box<MathNode>>,
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
    },
    Radical {
        index: Option<Vec<MathNode>>,
        radicand: Vec<MathNode>,
    },
    LargeOp {
        op: char,
        sub: Option<Vec<MathNode>>,
        sup: Option<Vec<MathNode>>,
    },
    Delimited {
        open: char,
        close: char,
        content: Vec<MathNode>,
    },
    Space(f32),
    Table(table::TableSpec),
    Diagram(tikz::DiagramSpec),
}

/// Kesalahan saat parsing LaTeX matematika, tabel, grafik, atau geometri
#[derive(Clone, Debug, PartialEq)]
pub struct MathParseError {
    pub message: String,
    pub position: usize,
}

impl std::fmt::Display for MathParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} pada posisi {}", self.message, self.position)
    }
}

impl std::error::Error for MathParseError {}
