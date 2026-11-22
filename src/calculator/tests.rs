use super::*;

fn arguments(shares: u32) -> JsonObject {
    let value = json!({"entry_price":"51.20", "stop_price":"50.70", "share_count":shares});
    object(value)
}

fn object(value: Value) -> JsonObject {
    match value {
        Value::Object(arguments) => arguments,
        _ => panic!("test fixture is a JSON object"),
    }
}

#[test]
fn exact_loss_and_tweak_are_validated() -> Result<(), String> {
    let default_loss = execute_maximum_planned_loss(&arguments(200))?;
    let tweaked_loss = execute_maximum_planned_loss(&arguments(100))?;
    assert_eq!(default_loss, "$100.00");
    assert_eq!(tweaked_loss, "$50.00");
    Ok(())
}

#[test]
fn untrusted_shape_and_domain_values_fail_without_panicking() {
    for value in [
        json!({"entry_price":51.20,"stop_price":"50.70","share_count":200}),
        json!({"entry_price":"51.20","stop_price":"50.70","share_count":200,"ticker":"X"}),
        json!({"entry_price":"51.20","stop_price":"50.70"}),
        json!({"entry_price":"51.20","stop_price":"50.70","share_count":-1}),
        json!({"entry_price":"51.20","stop_price":"50.70","share_count":0}),
        json!({"entry_price":"51.20","stop_price":"50.70","share_count":1.5}),
        json!({"entry_price":"50.70","stop_price":"50.70","share_count":200}),
        json!({"entry_price":"49.00","stop_price":"50.70","share_count":200}),
        json!({"entry_price":"51.20000","stop_price":"50.70","share_count":200}),
        json!({"entry_price":"0","stop_price":"50.70","share_count":200}),
        json!({"entry_price":"51.20","stop_price":"-1","share_count":200}),
        json!({"entry_price":"79228162514264337593543950335","stop_price":"1","share_count":200}),
    ] {
        assert!(execute_maximum_planned_loss(&object(value)).is_err());
    }
    for raw in ["1e2", "+1", " 1", "1_0", ".5", "5.", "1.2.3", "not-money"] {
        assert!(parse_price("price", raw).is_err());
    }
    assert!(execute_allowed_tool(&Ok(CallToolRequestParams::new(TOOL_NAME))).is_err());
    let unknown = CallToolRequestParams::new("place_order").with_arguments(arguments(200));
    assert!(execute_allowed_tool(&Ok(unknown)).is_err());
    assert!(execute_allowed_tool(&Err(ErrorData::invalid_params("broken", None))).is_err());
}

#[test]
fn tool_definition_advertises_only_the_validated_shape() {
    let tool = tool_definition();
    assert_eq!(tool.name.as_ref(), TOOL_NAME);
    let schema = tool.input_schema.as_ref();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["required"],
        json!(["entry_price", "stop_price", "share_count"])
    );
    assert_eq!(schema["properties"]["entry_price"]["type"], "string");
    assert_eq!(schema["properties"]["stop_price"]["type"], "string");
    assert_eq!(schema["properties"]["share_count"]["type"], "integer");
    assert_eq!(schema["properties"]["share_count"]["minimum"], 1);
    let description = tool.description.expect("calculator has a description");
    for exclusion in ["fees", "slippage", "gap"] {
        assert!(description.contains(exclusion));
    }
}

#[test]
fn allowed_call_returns_one_exact_unstyled_text_result() {
    let call = CallToolRequestParams::new(TOOL_NAME).with_arguments(arguments(200));
    let result = execute_allowed_tool(&Ok(call)).expect("allowed call succeeds");
    assert_eq!(result.is_error, Some(false));
    assert_eq!(result.content.len(), 1);
    assert_eq!(
        result.content[0].as_text().expect("text result").text,
        "$100.00"
    );
}

#[test]
fn unknown_tool_names_are_rejected_even_with_valid_arguments() {
    for name in [
        "place_order",
        "maximum_planned_loss_extra",
        "MAXIMUM_PLANNED_LOSS",
        "",
    ] {
        let call = CallToolRequestParams::new(name.to_owned()).with_arguments(arguments(200));
        let result = execute_allowed_tool(&Ok(call));
        let error = result.expect_err("unknown tool must not dispatch");
        assert!(error.message.contains("allowlist"));
    }
}

#[test]
fn absent_or_unparsed_calls_return_errors() {
    let missing = CallToolRequestParams::new(TOOL_NAME);
    let error = execute_allowed_tool(&Ok(missing)).expect_err("arguments required");
    assert!(error.message.contains("no arguments"));
    let unparsed = Err(ErrorData::invalid_params("broken input", None));
    let error = execute_allowed_tool(&unparsed).expect_err("parse error returned");
    assert!(error.message.contains("could not be parsed"));
}

#[test]
fn missing_and_unknown_fields_are_rejected() {
    for missing in ["entry_price", "stop_price", "share_count"] {
        let mut args = arguments(200);
        args.remove(missing);
        assert!(execute_maximum_planned_loss(&args).is_err());
    }
    let mut extra = arguments(200);
    extra.insert("ticker".to_string(), json!("X"));
    assert!(execute_maximum_planned_loss(&extra).is_err());
}

#[test]
fn non_string_prices_are_not_converted_from_floats() {
    for price in [json!(51.20), json!(51), json!(null), json!(true)] {
        for field in ["entry_price", "stop_price"] {
            let mut args = arguments(200);
            args.insert(field.to_string(), price.clone());
            assert!(execute_maximum_planned_loss(&args).is_err());
        }
    }
}

#[test]
fn shares_must_be_a_positive_u32() {
    for shares in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!("200"),
        json!(4294967296_u64),
        json!(null),
    ] {
        let mut args = arguments(200);
        args.insert("share_count".to_string(), shares);
        assert!(execute_maximum_planned_loss(&args).is_err());
    }
}

#[test]
fn plain_prices_accept_zero_to_four_fractional_digits() -> Result<(), String> {
    for raw in ["51", "51.2", "51.20", "51.200", "51.2000", "00051.20"] {
        assert!(parse_price("price", raw).is_ok());
    }
    let args = object(json!({"entry_price":"51.2001", "stop_price":"50.7000", "share_count":200}));
    assert_eq!(execute_maximum_planned_loss(&args)?, "$100.02");
    Ok(())
}

#[test]
fn malformed_or_nonpositive_prices_are_rejected() {
    for raw in [
        "", "0", "0.0000", "-1", "+1", "1e2", " 1", "1 ", "1_0", ".5", "5.", "1.2.3", "1.00000",
        "１２", "NaN", "inf",
    ] {
        assert!(
            parse_price("price", raw).is_err(),
            "accepted invalid price: {}",
            raw
        );
    }
}

#[test]
fn entry_must_be_strictly_above_the_stop() {
    for entry in ["50.70", "49.00"] {
        let mut args = arguments(200);
        args.insert("entry_price".to_string(), json!(entry));
        assert!(execute_maximum_planned_loss(&args).is_err());
    }
}

#[test]
fn decimal_subtraction_and_multiplication_are_exact() -> Result<(), String> {
    let args = object(json!({"entry_price":"0.10", "stop_price":"0.09", "share_count":100}));
    assert_eq!(execute_maximum_planned_loss(&args)?, "$1.00");
    let args = object(json!({"entry_price":"51.2", "stop_price":"50.7", "share_count":10}));
    assert_eq!(execute_maximum_planned_loss(&args)?, "$5.00");
    Ok(())
}

#[test]
fn decimal_overflow_is_an_error_not_a_panic() {
    assert!(parse_price("price", "79228162514264337593543950336").is_err());
    let args = object(
        json!({"entry_price":"79228162514264337593543950335", "stop_price":"1", "share_count":200}),
    );
    let error = execute_maximum_planned_loss(&args).expect_err("multiplication overflows");
    assert!(error.contains("exceeds exact decimal range"));
    let call = CallToolRequestParams::new(TOOL_NAME).with_arguments(args);
    assert!(execute_allowed_tool(&Ok(call)).is_err());
}
