use open_runo_persisted_queries::RGraphQL;

#[test]
fn compare_with_gateway_parser() {
    for source in [
        "{ health }",
        "query A { first: health } query B { second: health }",
        "query Get($id: ID!) { user(id: $id) { ...Info } } fragment Info on User { id }",
        "mutation Update { edit(text: \"日本語\") { id } }",
        "subscription Updates { event { id } }",
        "query Detail($b: Boolean!) { detail @include(if: $b) }",
        "{ search(input: {ids: [1, 2]}) { ... on Item { id } } }",
    ] {
        let legacy = async_graphql_parser::parse_query(source).unwrap();
        let checked = RGraphQL::check(source).unwrap();
        assert_eq!(legacy.operations.iter().count(), checked.operations.len());
        assert_eq!(legacy.fragments.len(), checked.fragments.len());
    }
    for bad in ["{", "query X { id", "query { item( }"] {
        assert!(async_graphql_parser::parse_query(bad).is_err());
        assert!(RGraphQL::check(bad).is_err());
    }
}
