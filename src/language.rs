use std::path::Path;

use crate::rules::{Rules, gdscript::GdScript, shader::Shader};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    GdScript,
    Shader,
}

impl Language {
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "gd" => Some(Self::GdScript),
            "gdshader" | "gdshaderinc" => Some(Self::Shader),
            _ => None,
        }
    }

    pub(crate) fn grammar(self) -> tree_sitter::Language {
        match self {
            Self::GdScript => tree_sitter_gdscript::LANGUAGE.into(),
            Self::Shader => tree_sitter_gdshader::LANGUAGE.into(),
        }
    }

    pub(crate) fn rules(self) -> &'static dyn Rules {
        match self {
            Self::GdScript => &GdScript,
            Self::Shader => &Shader,
        }
    }
}
