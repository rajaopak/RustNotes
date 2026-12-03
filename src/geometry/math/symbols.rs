/// Pemetaan perintah LaTeX ke karakter Unicode matematis
pub fn latex_command_to_char(cmd: &str) -> Option<char> {
    match cmd {
        // Huruf Yunani kecil
        "alpha" => Some('α'),
        "beta" => Some('β'),
        "gamma" => Some('γ'),
        "delta" => Some('δ'),
        "epsilon" | "varepsilon" => Some('ε'),
        "zeta" => Some('ζ'),
        "eta" => Some('η'),
        "theta" | "vartheta" => Some('θ'),
        "iota" => Some('ι'),
        "kappa" => Some('κ'),
        "lambda" => Some('λ'),
        "mu" => Some('μ'),
        "nu" => Some('ν'),
        "xi" => Some('ξ'),
        "pi" | "varpi" => Some('π'),
        "rho" | "varrho" => Some('ρ'),
        "sigma" | "varsigma" => Some('σ'),
        "tau" => Some('τ'),
        "upsilon" => Some('υ'),
        "phi" | "varphi" => Some('φ'),
        "chi" => Some('χ'),
        "psi" => Some('ψ'),
        "omega" => Some('ω'),

        // Huruf Yunani besar
        "Gamma" => Some('Γ'),
        "Delta" => Some('Δ'),
        "Theta" => Some('Θ'),
        "Lambda" => Some('Λ'),
        "Xi" => Some('Ξ'),
        "Pi" => Some('Π'),
        "Sigma" => Some('Σ'),
        "Upsilon" => Some('Υ'),
        "Phi" => Some('Φ'),
        "Psi" => Some('Ψ'),
        "Omega" => Some('Ω'),

        // Operator & Simbol Matematika
        "pm" => Some('±'),
        "mp" => Some('∓'),
        "times" => Some('×'),
        "div" => Some('÷'),
        "cdot" => Some('·'),
        "circ" => Some('∘'),
        "bullet" => Some('•'),
        "star" => Some('⋆'),
        "leq" | "le" => Some('≤'),
        "geq" | "ge" => Some('≥'),
        "neq" | "ne" => Some('≠'),
        "approx" => Some('≈'),
        "equiv" => Some('≡'),
        "sim" => Some('∼'),
        "propto" => Some('∝'),
        "infty" => Some('∞'),
        "partial" => Some('∂'),
        "nabla" => Some('∇'),
        "hbar" => Some('ℏ'),
        "ell" => Some('ℓ'),
        "in" => Some('∈'),
        "notin" => Some('∉'),
        "subset" => Some('⊂'),
        "subseteq" => Some('⊆'),
        "supset" => Some('⊃'),
        "supseteq" => Some('⊇'),
        "cup" => Some('∪'),
        "cap" => Some('∩'),
        "emptyset" => Some('∅'),
        "to" | "rightarrow" => Some('→'),
        "leftarrow" => Some('←'),
        "leftrightarrow" => Some('↔'),
        "Rightarrow" | "implies" => Some('⇒'),
        "Leftarrow" => Some('⇐'),
        "Leftrightarrow" | "iff" => Some('⇔'),
        "mapsto" => Some('↦'),
        "forall" => Some('∀'),
        "exists" => Some('∃'),
        "nexists" => Some('∄'),
        "dots" | "cdots" | "ldots" => Some('…'),
        "langle" => Some('⟨'),
        "rangle" => Some('⟩'),
        "mid" => Some('∣'),
        "parallel" => Some('∥'),
        "perp" => Some('⊥'),
        "angle" => Some('∠'),
        "therefore" => Some('∴'),
        "because" => Some('∵'),
        "vee" | "lor" => Some('∨'),
        "wedge" | "land" => Some('∧'),
        "neg" | "lnot" => Some('¬'),
        "top" => Some('⊤'),
        "bot" => Some('⊥'),
        "aleph" => Some('ℵ'),
        "cong" => Some('≅'),
        "prime" => Some('′'),
        "dag" | "dagger" => Some('†'),
        "ddag" | "ddagger" => Some('‡'),
        "degree" => Some('°'),
        _ => None,
    }
}

/// Menentukan apakah perintah merupakan nama fungsi matematika standar (dicetak tegak/roman)
#[inline]
pub fn is_standard_function_name(cmd: &str) -> bool {
    matches!(
        cmd,
        "sin"
            | "cos"
            | "tan"
            | "sec"
            | "csc"
            | "cot"
            | "arcsin"
            | "arccos"
            | "arctan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "coth"
            | "sech"
            | "csch"
            | "ln"
            | "log"
            | "exp"
            | "lg"
            | "det"
            | "dim"
            | "gcd"
            | "deg"
            | "hom"
            | "ker"
            | "arg"
            | "max"
            | "min"
            | "sup"
            | "inf"
            | "lim"
    )
}
