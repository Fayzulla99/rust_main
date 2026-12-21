use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn calculate(a: f64, b: f64, operator: &str) -> Result<f64, JsValue> {
    match operator {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),

        "/" => {
            if b == 0.0 {
                return Err(JsValue::from_str(
                    "0 ga bo'lish mumkin emas!"
                ));
            }

            Ok(a / b)
        }

        _ => Err(JsValue::from_str("Noto'g'ri operator")),
    }
}