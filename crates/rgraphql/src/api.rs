use crate::{
    parser, tokenize, validate, Document, LexError, ParseError, Token, TokenKind, ValidationError,
};

/// Stable entry point for RGraphQL clients.
pub struct RGraphQL;

#[derive(Debug)]
pub enum RGraphQLError {
    Limit,
    Syntax(ParseError),
    Invalid(Vec<ValidationError>),
    MissingOperation,
}

impl std::fmt::Display for RGraphQLError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Limit => f.write_str("RGraphQL document limit exceeded"),
            Self::Syntax(_) => f.write_str("RGraphQL syntax error"),
            Self::Invalid(_) => f.write_str("RGraphQL structural validation failed"),
            Self::MissingOperation => f.write_str("RGraphQL operation required"),
        }
    }
}
impl std::error::Error for RGraphQLError {}

impl RGraphQL {
    pub fn tokenize_into<S: crate::TokenSink>(source: &str, sink: &mut S) -> Result<(), LexError> {
        crate::rgraphql_tokenize_into(source, sink)
    }
    pub fn tokenize(source: &str) -> Result<Vec<Token>, LexError> {
        tokenize(source)
    }
    pub fn parse(source: &str) -> Result<Document, ParseError> {
        parser::parse_document_tokens(tokenize(source)?, true)
    }
    pub fn validate(document: &Document) -> Vec<ValidationError> {
        validate(document)
    }

    /// Bounded preflight for persisted operations. Schema checks belong to the executor.
    pub fn check(source: &str) -> Result<Document, RGraphQLError> {
        if source.len() > 262144 {
            return Err(RGraphQLError::Limit);
        }
        let tokens = tokenize(source).map_err(|e| RGraphQLError::Syntax(e.into()))?;
        if tokens.len() > 16384 {
            return Err(RGraphQLError::Limit);
        }
        let mut depth = 0usize;

        for token in &tokens {
            match &token.kind {
                TokenKind::BraceL | TokenKind::BracketL | TokenKind::ParenL => depth += 1,
                TokenKind::BraceR | TokenKind::BracketR | TokenKind::ParenR => {
                    depth = depth.saturating_sub(1)
                }

                _ => {}
            }
            if depth > 64 {
                return Err(RGraphQLError::Limit);
            }
        }
        let doc = parser::parse_document_tokens(tokens, true).map_err(RGraphQLError::Syntax)?;
        if doc.fragments.len() > 64 {
            return Err(RGraphQLError::Limit);
        }
        if doc.operations.is_empty() {
            return Err(RGraphQLError::MissingOperation);
        }
        let errors = validate(&doc);
        if errors.is_empty() {
            Ok(doc)
        } else {
            Err(RGraphQLError::Invalid(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registered_operations() {
        for source in [
            "{ hello }",
            "mutation Save { save }",
            "subscription Watch { changed }",
        ] {
            assert!(RGraphQL::check(source).is_ok());
        }
        for source in [
            "{",
            "{}",
            "query A { a } query A { b }",
            "fragment A on User { id }",
            "{ item(id:$missing) }",
        ] {
            assert!(RGraphQL::check(source).is_err(), "{source}");
        }
    }
    #[test]
    fn bounded_input() {
        assert!(matches!(
            RGraphQL::check(&"{ field ".repeat(65)),
            Err(RGraphQLError::Limit)
        ));
        assert!(matches!(
            RGraphQL::check(&" ".repeat(262145)),
            Err(RGraphQLError::Limit)
        ));
    }
}
