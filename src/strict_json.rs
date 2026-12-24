// Import the error helper - Purpose: Refusals are schema errors
use crate::error_model::{error_model_schema, Outcome};
// Import the visiting pieces - Purpose: Walk the document and see every key
use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the value types - Purpose: Build the parsed document
use serde_json::{Map, Number, Value};
// Import formatting - Purpose: Describe what was expected
use std::fmt;

// Define the walker - Purpose: A value reader that refuses repeated keys
struct StrictValue;

// Implement the seed - Purpose: Recurse with the same rule
impl<'de> DeserializeSeed<'de> for StrictValue {
    // Name the result - Purpose: An ordinary JSON value
    type Value = Value;
    // Define reading - Purpose: Accept any JSON kind
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        // Visit whatever comes - Purpose: The visitor handles each kind
        deserializer.deserialize_any(self)
    }
}

// Implement the visitor - Purpose: One arm per JSON kind
impl<'de> Visitor<'de> for StrictValue {
    // Name the result - Purpose: An ordinary JSON value
    type Value = Value;
    // Describe the expectation - Purpose: Required for error text
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        // Write it - Purpose: Plain words
        formatter.write_str("a JSON value")
    }
    // Accept a truth value - Purpose: Keep it
    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        // Return it - Purpose: As read
        Ok(Value::Bool(value))
    }
    // Accept a negative whole number - Purpose: Keep it
    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        // Return it - Purpose: As read
        Ok(Value::Number(value.into()))
    }
    // Accept a whole number - Purpose: Keep it
    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        // Return it - Purpose: As read
        Ok(Value::Number(value.into()))
    }
    // Accept a decimal number - Purpose: Keep it when finite
    fn visit_f64<E: Error>(self, value: f64) -> Result<Value, E> {
        // Return it or refuse - Purpose: JSON has no infinity
        Number::from_f64(value).map(Value::Number).ok_or_else(|| E::custom("a number is not finite"))
    }
    // Accept text - Purpose: Keep it
    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        // Return it - Purpose: As read
        Ok(Value::String(value.to_string()))
    }
    // Accept null - Purpose: Keep it
    fn visit_unit<E>(self) -> Result<Value, E> {
        // Return it - Purpose: As read
        Ok(Value::Null)
    }
    // Accept a list - Purpose: Apply the rule inside it
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Start empty - Purpose: Collect the items
        let mut items = Vec::new();
        // Read each item - Purpose: Recurse strictly
        while let Some(item) = access.next_element_seed(StrictValue)? {
            // Keep it - Purpose: In order
            items.push(item);
        }
        // Return the list - Purpose: Hand it back
        Ok(Value::Array(items))
    }
    // Accept an object - Purpose: Refuse a key seen twice
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Start empty - Purpose: Collect the members
        let mut members = Map::new();
        // Read each key - Purpose: Decoded keys are compared
        while let Some(key) = access.next_key::<String>()? {
            // Refuse a repeat - Purpose: Two values must never silently become one
            if members.contains_key(&key) {
                // Report it - Purpose: Name the key
                return Err(A::Error::custom(format!("the key \"{key}\" is repeated in one object")));
            }
            // Read the value - Purpose: Recurse strictly
            let value = access.next_value_seed(StrictValue)?;
            // Keep the member - Purpose: Store it
            members.insert(key, value);
        }
        // Return the object - Purpose: Hand it back
        Ok(Value::Object(members))
    }
}

// Define a function called strict_json_parse - Purpose: The only door for JSON from outside
pub fn strict_json_parse(bytes: &[u8], what: &str) -> Outcome<Value> {
    // Make the reader - Purpose: It limits nesting depth by itself
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    // Walk the document and demand nothing after it - Purpose: Trailing text is refused
    let parsed = StrictValue.deserialize(&mut reader).and_then(|value| reader.end().map(|()| value));
    // Turn failures into schema errors - Purpose: The message carries line and column
    parsed.map_err(|error| error_model_schema(&format!("the {what} is not acceptable JSON: {error}")))
}
