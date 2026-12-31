// Copyright 2026 Brian Langenberger
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use crate::{define_syntax, underliner};
use crate::syntax::{Highlight, color};
use logos::Logos;

#[derive(Logos, Debug)]
#[logos(skip r"[ \t\n]+")]
enum SqlToken {
    #[regex("ADD", ignore(case))]
    #[regex("CONSTRAINT", ignore(case))]
    #[regex("ALL", ignore(case))]
    #[regex("ALTER", ignore(case))]
    #[regex("COLUMN", ignore(case))]
    #[regex("COMMIT", ignore(case))]
    #[regex("TABLE", ignore(case))]
    #[regex("AND", ignore(case))]
    #[regex("ANY", ignore(case))]
    #[regex("AS", ignore(case))]
    #[regex("ASC", ignore(case))]
    #[regex("BACKUP", ignore(case))]
    #[regex("DATABASE", ignore(case))]
    #[regex("BEGIN", ignore(case))]
    #[regex("BETWEEN", ignore(case))]
    #[regex("CHECK", ignore(case))]
    #[regex("CREATE", ignore(case))]
    #[regex("INDEX", ignore(case))]
    #[regex("REPLACE", ignore(case))]
    #[regex("VIEW", ignore(case))]
    #[regex("PROCEDURE", ignore(case))]
    #[regex("UNIQUE", ignore(case))]
    #[regex("DEFAULT", ignore(case))]
    #[regex("DELETE", ignore(case))]
    #[regex("INSERT", ignore(case))]
    #[regex("BEFORE", ignore(case))]
    #[regex("TRIGGER", ignore(case))]
    #[regex("DESC", ignore(case))]
    #[regex("DISTINCT", ignore(case))]
    #[regex("DROP", ignore(case))]
    #[regex("EXEC", ignore(case))]
    #[regex("FOREIGN", ignore(case))]
    #[regex("KEY", ignore(case))]
    #[regex("FROM", ignore(case))]
    #[regex("FULL", ignore(case))]
    #[regex("OUTER", ignore(case))]
    #[regex("EXISTS", ignore(case))]
    #[regex("INNER", ignore(case))]
    #[regex("JOIN", ignore(case))]
    #[regex("GROUP", ignore(case))]
    #[regex("BY", ignore(case))]
    #[regex("HAVING", ignore(case))]
    #[regex("IN", ignore(case))]
    #[regex("IS", ignore(case))]
    #[regex("NULL", ignore(case))]
    #[regex("NOT", ignore(case))]
    #[regex("LIKE", ignore(case))]
    #[regex("LIMIT", ignore(case))]
    #[regex("OR", ignore(case))]
    #[regex("ORDER", ignore(case))]
    #[regex("PRIMARY", ignore(case))]
    #[regex("RIGHT", ignore(case))]
    #[regex("ROWNUM", ignore(case))]
    #[regex("SELECT", ignore(case))]
    #[regex("INTO", ignore(case))]
    #[regex("TOP", ignore(case))]
    #[regex("SET", ignore(case))]
    #[regex("TRUNCATE", ignore(case))]
    #[regex("UNION", ignore(case))]
    #[regex("UPDATE", ignore(case))]
    #[regex("VALUES", ignore(case))]
    #[regex("WHERE", ignore(case))]
    #[regex("ON", ignore(case))]
    #[regex("USING", ignore(case))]
    #[regex("CASCADE", ignore(case))]
    #[regex("REFERENCES", ignore(case))]
    #[regex("ENGINE", ignore(case))]
    #[regex("MIN", ignore(case))]
    #[regex("MAX", ignore(case))]
    #[regex("CONCAT", ignore(case))]
    #[regex("COUNT", ignore(case))]
    #[regex("AUTOINCREMENT", ignore(case))]
    #[regex("AUTO_INCREMENT", ignore(case))]
    #[regex("UNSIGNED", ignore(case))]
    #[regex("ZEROFILL", ignore(case))]
    Keyword,
    #[regex(r"BIT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"TINYINT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex("BOOL", ignore(case))]
    #[regex(r"SMALLINT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"MEDIUMINT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"INT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"DECIMAL(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"CHAR(\([0-9]+\))?", ignore(case))]
    #[regex(r"VARCHAR(\([0-9]+\))?", ignore(case))]
    #[regex("REAL", ignore(case))]
    #[regex("TEXT", ignore(case))]
    #[regex("BLOB", ignore(case))]
    #[regex(r"INTEGER(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"BIGINT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"FLOAT(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"DOUBLE(\([0-9]+(\s*,\s*[0-9]+)?\))?", ignore(case))]
    #[regex(r"DATE", ignore(case))]
    #[regex(r"TIME", ignore(case))]
    #[regex(r"DATETIME", ignore(case))]
    #[regex(r"TIMESTAMP", ignore(case))]
    Type,
    #[regex("CASE", ignore(case))]
    #[regex("WHEN", ignore(case))]
    #[regex("IF", ignore(case))]
    #[regex("THEN", ignore(case))]
    #[regex("ELSE", ignore(case))]
    #[regex("ELSEIF", ignore(case))]
    #[regex("LOOP", ignore(case))]
    #[regex("CONTINUE", ignore(case))]
    #[regex("EXIT", ignore(case))]
    #[regex("FOR", ignore(case))]
    #[regex("FOREACH", ignore(case))]
    #[regex("WHILE", ignore(case))]
    #[regex("END", ignore(case))]
    #[regex("RAISE", ignore(case))]
    #[regex("EXCEPTION", ignore(case))]
    #[regex("NOTICE", ignore(case))]
    #[regex("RETURN", ignore(case))]
    Flow,
    #[regex("'([^']|\\')*'")]
    #[regex(r#"\"([^\\\"]|\\.)*\""#)]
    String,
    #[regex("--.*", allow_greedy = true)]
    Comment,
    #[regex("[[:alpha:]_][[:alnum:]_]+", priority = 3)]
    #[regex("`[^`]+`")]
    Identifier,
}

impl TryFrom<SqlToken> for Highlight {
    type Error = ();

    fn try_from(t: SqlToken) -> Result<Highlight, ()> {
        match t {
            SqlToken::Keyword => Ok(color::KEYWORD),
            SqlToken::Type => Ok(color::TYPE),
            SqlToken::Flow => Ok(color::FLOW),
            SqlToken::String => Ok(color::STRING),
            SqlToken::Comment => Ok(color::COMMENT),
            SqlToken::Identifier => Err(()),
        }
    }
}

#[derive(Logos, Debug)]
#[logos(skip r"[ \t\n]+")]
enum SqlDef {
    #[regex("CREATE TABLE [[:alpha:]_][[:alnum:]_]*", ignore(case))]
    #[regex("CREATE TABLE `[^`]+`", ignore(case))]
    #[regex("CREATE VIEW [[:alpha:]_][[:alnum:]_]*", ignore(case))]
    #[regex("CREATE VIEW `[^`]+`", ignore(case))]
    Definition,
}

#[derive(Debug)]
pub struct Sql;

impl std::fmt::Display for Sql {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        "SQL".fmt(f)
    }
}

define_syntax!(Sql, SqlToken, underliner!(SqlDef));
