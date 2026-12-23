use std::fmt::{Display, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nucleotide {
    A, // Adenine
    G, // Guanine
    C, // Cytosine
    T, // Thymine
    U, // Uracil
}

impl Display for Nucleotide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char((*self).into())
    }
}

impl TryFrom<char> for Nucleotide {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value.to_ascii_lowercase() {
            'a' => Ok(Self::A),
            'g' => Ok(Self::G),
            'c' => Ok(Self::C),
            't' => Ok(Self::T),
            'u' => Ok(Self::U),
            _ => Err(format!("\"{value}\" is not a nucleotide")),
        }
    }
}

impl From<Nucleotide> for char {
    fn from(value: Nucleotide) -> Self {
        match value {
            Nucleotide::A => 'A',
            Nucleotide::G => 'G',
            Nucleotide::C => 'C',
            Nucleotide::T => 'T',
            Nucleotide::U => 'U',
        }
    }
}
