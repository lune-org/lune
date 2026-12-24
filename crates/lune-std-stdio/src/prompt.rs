use std::{fmt, str::FromStr};

use dialoguer::{
    Confirm, Input, MultiSelect, Select,
    theme::{ColorfulTheme, SimpleTheme, Theme},
};
use mlua::prelude::*;

#[derive(Debug, Default, Clone, Copy)]
pub enum PromptKind {
    #[default]
    Text,
    Confirm,
    Select,
    MultiSelect,
}

impl PromptKind {
    const ALL: [PromptKind; 4] = [Self::Text, Self::Confirm, Self::Select, Self::MultiSelect];
}

impl FromStr for PromptKind {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "confirm" => Ok(Self::Confirm),
            "select" => Ok(Self::Select),
            "multiselect" => Ok(Self::MultiSelect),
            _ => Err(()),
        }
    }
}

impl fmt::Display for PromptKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Text => "Text",
                Self::Confirm => "Confirm",
                Self::Select => "Select",
                Self::MultiSelect => "MultiSelect",
            }
        )
    }
}

impl FromLua for PromptKind {
    fn from_lua(value: LuaValue, _: &Lua) -> LuaResult<Self> {
        if let LuaValue::Nil = value {
            Ok(Self::default())
        } else if let LuaValue::String(s) = value {
            let s = s.to_str()?;
            s.parse().map_err(|()| LuaError::FromLuaConversionError {
                from: "string",
                to: "PromptKind".to_string(),
                message: Some(format!(
                    "Invalid prompt kind '{s}', valid kinds are:\n{}",
                    PromptKind::ALL
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            })
        } else {
            Err(LuaError::FromLuaConversionError {
                from: "nil",
                to: "PromptKind".to_string(),
                message: None,
            })
        }
    }
}

pub struct PromptOptions {
    pub kind: PromptKind,
    pub text: Option<String>,
    pub default_string: Option<String>,
    pub default_bool: Option<bool>,
    pub options: Option<Vec<String>>,
    pub formatting: bool,
}

impl FromLuaMulti for PromptOptions {
    fn from_lua_multi(mut values: LuaMultiValue, lua: &Lua) -> LuaResult<Self> {
        // Argument #1 - prompt kind (optional)
        let kind = values
            .pop_front()
            .map(|value| PromptKind::from_lua(value, lua))
            .transpose()?
            .unwrap_or_default();
        // Argument #2 - prompt text (optional)
        let text = values
            .pop_front()
            .map(|text| String::from_lua(text, lua))
            .transpose()?;
        // Argument #3 - default value / options,
        // this is different per each prompt kind
        let (default_bool, default_string, options) = match values.pop_front() {
            None => (None, None, None),
            Some(options) => match options {
                LuaValue::Nil => (None, None, None),
                LuaValue::Boolean(b) => (Some(b), None, None),
                LuaValue::String(s) => (
                    None,
                    Some(String::from_lua(LuaValue::String(s), lua)?),
                    None,
                ),
                LuaValue::Table(t) => (
                    None,
                    None,
                    Some(Vec::<String>::from_lua(LuaValue::Table(t), lua)?),
                ),
                value => {
                    return Err(LuaError::FromLuaConversionError {
                        from: value.type_name(),
                        to: "PromptOptions".to_string(),
                        message: Some("Argument #3 must be a boolean, table, or nil".to_string()),
                    });
                }
            },
        };
        // Argument #4 - extra options (optional), currently only
        // `formatting` which defaults to true for backwards compatibility
        let formatting = match values.pop_front() {
            None => true,
            Some(LuaValue::Nil) => true,
            Some(LuaValue::Table(t)) => match t.get::<LuaValue>("formatting")? {
                LuaValue::Nil => true,
                LuaValue::Boolean(b) => b,
                value => {
                    return Err(LuaError::FromLuaConversionError {
                        from: value.type_name(),
                        to: "PromptOptions".to_string(),
                        message: Some("Option 'formatting' must be a boolean or nil".to_string()),
                    });
                }
            },
            Some(value) => {
                return Err(LuaError::FromLuaConversionError {
                    from: value.type_name(),
                    to: "PromptOptions".to_string(),
                    message: Some("Argument #4 must be a table or nil".to_string()),
                });
            }
        };
        /*
            Make sure we got the required values for the specific prompt kind:

            - "Confirm" requires a message to be present so the user knows what they are confirming
            - "Select" and "MultiSelect" both require a table of options to choose from
        */
        if matches!(kind, PromptKind::Confirm) && text.is_none() {
            return Err(LuaError::FromLuaConversionError {
                from: "nil",
                to: "PromptOptions".to_string(),
                message: Some("Argument #2 missing or nil".to_string()),
            });
        }
        if matches!(kind, PromptKind::Select | PromptKind::MultiSelect) && options.is_none() {
            return Err(LuaError::FromLuaConversionError {
                from: "nil",
                to: "PromptOptions".to_string(),
                message: Some("Argument #3 missing or nil".to_string()),
            });
        }
        // All good, return the prompt options
        Ok(Self {
            kind,
            text,
            default_string,
            default_bool,
            options,
            formatting,
        })
    }
}

#[derive(Debug, Clone)]
pub enum PromptResult {
    String(String),
    Boolean(bool),
    Index(usize),
    Indices(Vec<usize>),
    None,
}

impl IntoLua for PromptResult {
    fn into_lua(self, lua: &Lua) -> LuaResult<LuaValue> {
        Ok(match self {
            Self::String(s) => LuaValue::String(lua.create_string(&s)?),
            Self::Boolean(b) => LuaValue::Boolean(b),
            Self::Index(i) => LuaValue::Number(i as f64),
            Self::Indices(v) => v.into_lua(lua)?,
            Self::None => LuaValue::Nil,
        })
    }
}

/**
    Resolves the result of an unformatted text prompt from a raw line
    read from stdin, stripping only the trailing line ending so that
    any other whitespace the user typed is preserved. An empty line
    falls back to the default value, if one was given, since there is
    no interactive editing to pre-fill it with.
*/
#[must_use]
pub fn unformatted_text_result(line: &str, default: Option<String>) -> String {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = line.strip_suffix('\r').unwrap_or(line);
    if line.is_empty() {
        default.unwrap_or_default()
    } else {
        line.to_string()
    }
}

pub fn prompt(options: PromptOptions) -> LuaResult<PromptResult> {
    let colorful_theme = ColorfulTheme::default();
    let simple_theme = SimpleTheme;
    // Unformatted text prompts do not go through here at all, they are
    // handled as a plain write + read of a line in the stdio library.
    // For the other prompt kinds, disabling formatting removes the
    // colors and symbols of the colorful theme.
    let theme: &dyn Theme = if options.formatting {
        &colorful_theme
    } else {
        &simple_theme
    };
    match options.kind {
        PromptKind::Text => {
            let input: String = Input::with_theme(theme)
                .allow_empty(true)
                .with_prompt(options.text.unwrap_or_default())
                .with_initial_text(options.default_string.unwrap_or_default())
                .interact_text()
                .into_lua_err()?;
            Ok(PromptResult::String(input))
        }
        PromptKind::Confirm => {
            let mut prompt = Confirm::with_theme(theme);
            if let Some(b) = options.default_bool {
                prompt = prompt.default(b);
            }
            let result = prompt
                .with_prompt(options.text.expect("Missing text in prompt options"))
                .interact()
                .into_lua_err()?;
            Ok(PromptResult::Boolean(result))
        }
        PromptKind::Select => {
            let chosen = Select::with_theme(theme)
                .with_prompt(options.text.unwrap_or_default())
                .items(options.options.expect("Missing options in prompt options"))
                .interact_opt()
                .into_lua_err()?;
            Ok(match chosen {
                Some(idx) => PromptResult::Index(idx + 1),
                None => PromptResult::None,
            })
        }
        PromptKind::MultiSelect => {
            let chosen = MultiSelect::with_theme(theme)
                .with_prompt(options.text.unwrap_or_default())
                .items(options.options.expect("Missing options in prompt options"))
                .interact_opt()
                .into_lua_err()?;
            Ok(match chosen {
                None => PromptResult::None,
                Some(indices) => {
                    PromptResult::Indices(indices.iter().map(|idx| *idx + 1).collect())
                }
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_prompt_options(lua: &Lua, code: &str) -> LuaResult<PromptOptions> {
        let values: LuaMultiValue = lua.load(code).eval()?;
        PromptOptions::from_lua_multi(values, lua)
    }

    #[test]
    fn formatting_defaults_to_true() -> LuaResult<()> {
        let lua = Lua::new();
        let options = parse_prompt_options(&lua, r#"return "text", "Name""#)?;
        assert!(options.formatting);
        let options = parse_prompt_options(&lua, r#"return "text", "Name", nil, nil"#)?;
        assert!(options.formatting);
        let options = parse_prompt_options(&lua, r#"return "text", "Name", nil, {}"#)?;
        assert!(options.formatting);
        Ok(())
    }

    #[test]
    fn formatting_can_be_disabled() -> LuaResult<()> {
        let lua = Lua::new();
        let options =
            parse_prompt_options(&lua, r#"return "text", "> ", nil, { formatting = false }"#)?;
        assert!(!options.formatting);
        // The options table must not be confused with select options in argument #3
        let options = parse_prompt_options(
            &lua,
            r#"return "select", "Pick", { "one", "two" }, { formatting = false }"#,
        )?;
        assert!(!options.formatting);
        assert_eq!(
            options.options,
            Some(vec!["one".to_string(), "two".to_string()])
        );
        Ok(())
    }

    #[test]
    fn formatting_must_be_a_table() {
        let lua = Lua::new();
        assert!(parse_prompt_options(&lua, r#"return "text", "Name", nil, false"#).is_err());
        assert!(
            parse_prompt_options(&lua, r#"return "text", "Name", nil, { formatting = "no" }"#)
                .is_err()
        );
    }

    #[test]
    fn unformatted_text_strips_only_line_ending() {
        assert_eq!(unformatted_text_result("hello\n", None), "hello");
        assert_eq!(unformatted_text_result("hello\r\n", None), "hello");
        assert_eq!(unformatted_text_result("  hello  \n", None), "  hello  ");
        assert_eq!(unformatted_text_result("hello", None), "hello");
    }

    #[test]
    fn unformatted_text_empty_line_uses_default() {
        assert_eq!(unformatted_text_result("\n", None), "");
        assert_eq!(
            unformatted_text_result("\n", Some("fallback".to_string())),
            "fallback"
        );
        assert_eq!(
            unformatted_text_result("typed\n", Some("fallback".to_string())),
            "typed"
        );
    }
}
