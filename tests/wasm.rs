use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn test_parse() {
    let result =
        tree_sitter_python_wasm_repro::parse_python("def main():\n    print(\"Hello, World!\")");
    assert!(result.contains("function_definition"));
}
