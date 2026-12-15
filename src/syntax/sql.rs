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
    #[token("ADD")]
    #[token("CONSTRAINT")]
    #[token("ALL")]
    #[token("ALTER")]
    #[token("COLUMN")]
    #[token("COMMIT")]
    #[token("TABLE")]
    #[token("AND")]
    #[token("ANY")]
    #[token("AS")]
    #[token("ASC")]
    #[token("BACKUP")]
    #[token("DATABASE")]
    #[token("BEGIN")]
    #[token("BETWEEN")]
    #[token("CHECK")]
    #[token("CREATE")]
    #[token("INDEX")]
    #[token("REPLACE")]
    #[token("VIEW")]
    #[token("PROCEDURE")]
    #[token("UNIQUE")]
    #[token("DEFAULT")]
    #[token("DELETE")]
    #[token("INSERT")]
    #[token("BEFORE")]
    #[token("TRIGGER")]
    #[token("DESC")]
    #[token("DISTINCT")]
    #[token("DROP")]
    #[token("EXEC")]
    #[token("FOREIGN")]
    #[token("KEY")]
    #[token("FROM")]
    #[token("FULL")]
    #[token("OUTER")]
    #[token("EXISTS")]
    #[token("INNER")]
    #[token("JOIN")]
    #[token("GROUP")]
    #[token("BY")]
    #[token("HAVING")]
    #[token("IN")]
    #[token("IS")]
    #[token("NULL")]
    #[token("NOT")]
    #[token("LIKE")]
    #[token("LIMIT")]
    #[token("OR")]
    #[token("ORDER")]
    #[token("PRIMARY")]
    #[token("RIGHT")]
    #[token("ROWNUM")]
    #[token("SELECT")]
    #[token("INTO")]
    #[token("TOP")]
    #[token("SET")]
    #[token("TRUNCATE")]
    #[token("UNION")]
    #[token("UPDATE")]
    #[token("VALUES")]
    #[token("WHERE")]
    #[token("ON")]
    #[token("USING")]
    #[token("CASCADE")]
    #[token("REFERENCES")]
    #[token("ENGINE")]
    #[token("MIN")]
    #[token("MAX")]
    #[token("CONCAT")]
    #[token("COUNT")]
    #[token("AUTOINCREMENT")]
    Keyword,
    #[regex(r"BIT\([0-9]+\)")]
    #[regex(r"TINYINT\([0-9]+\)")]
    #[token("BOOL")]
    #[regex(r"SMALLINT\([0-9]+\)")]
    #[regex(r"MEDIUMINT\([0-9]+\)")]
    #[regex(r"INT\([0-9]+\)")]
    #[token("INTEGER")]
    #[regex(r"VARCHAR\([0-9]+\)")]
    #[token("VARCHAR")]
    #[token("REAL")]
    #[token("TEXT")]
    #[token("BLOB")]
    #[regex(r"INTEGER\([0-9]+\)")]
    #[regex(r"BIGINT\([0-9]+\)")]
    #[regex(r"FLOAT\([0-9]+\)")]
    #[regex(r"DOUBLE\([0-9]+\)")]
    Type,
    #[token("CASE")]
    #[token("WHEN")]
    #[token("IF")]
    #[token("THEN")]
    #[token("ELSE")]
    #[token("ELSEIF")]
    #[token("LOOP")]
    #[token("CONTINUE")]
    #[token("EXIT")]
    #[token("FOR")]
    #[token("FOREACH")]
    #[token("WHILE")]
    #[token("END")]
    #[token("RAISE")]
    #[token("EXCEPTION")]
    #[token("NOTICE")]
    #[token("RETURN")]
    Flow,
    #[regex("'([^']|\\')*'")]
    #[regex(r#"\"([^\\\"]|\\.)*\""#)]
    String,
    #[regex("--.*", allow_greedy = true)]
    Comment,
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
        }
    }
}

#[derive(Logos, Debug)]
#[logos(skip r"[ \t\n]+")]
enum SqlDef {
    #[regex("CREATE TABLE [[:alpha:]_][[:alnum:]_]*")]
    #[regex("CREATE TABLE `[^`]+`")]
    #[regex("CREATE VIEW [[:alpha:]_][[:alnum:]_]*")]
    #[regex("CREATE VIEW `[^`]+`")]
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
