use rgraphql::{OperationType, RGraphQL};

#[test]
fn old_functions_and_facade_agree() {
    for input in [
        "{ hello }",
        "query Get($id: ID!) { user(id: $id) { ...Info } } fragment Info on User { name }",
        "mutation Edit { update(label: \"日本語\") { id } }",
        "query Info($visible: Boolean!) { alias: title @include(if: $visible) }",
    ] {
        let legacy = rgraphql::parse(input).unwrap();
        assert_eq!(legacy, rgraphql::rgraphql_parse(input).unwrap());
        assert_eq!(
            rgraphql::rgraphql_validate(&legacy),
            rgraphql::validate(&legacy)
        );
        assert_eq!(
            rgraphql::rgraphql_tokenize(input).unwrap(),
            RGraphQL::tokenize(input).unwrap()
        );
        assert_eq!(
            rgraphql::tokenize(input).unwrap(),
            RGraphQL::tokenize(input).unwrap()
        );
        assert_eq!(legacy, RGraphQL::parse(input).unwrap());
        assert_eq!(legacy, RGraphQL::check(input).unwrap());
        assert_eq!(rgraphql::validate(&legacy), RGraphQL::validate(&legacy));
    }
}

#[test]
fn subscription_syntax_is_additive() {
    let input = "subscription Watch { changed { id } }";
    assert!(rgraphql::parse(input).is_err());
    assert_eq!(
        RGraphQL::check(input).unwrap().operations[0].operation,
        OperationType::Subscription
    );
}

#[cfg(feature = "poem")]
#[test]
fn legacy_request_name_still_works() {
    use rgraphql::poem_adapter::{GraphQLRequest, RGraphQLRequest};
    let req: RGraphQLRequest = GraphQLRequest::new("{ hello }");
    assert_eq!(
        req.parse_query().unwrap(),
        RGraphQL::check("{ hello }").unwrap()
    );
}
