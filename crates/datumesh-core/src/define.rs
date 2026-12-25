//! The define-time check of a function descriptor under a name (2.5, section 7,
//! `spec-0.5.0`).

use crate::descriptor::FunctionDescriptor;
use crate::error::{err, index, ErrorCode, Result};
use crate::lexical;
use crate::model::Scalar;
use crate::object::parse_object_key;

/// The checks define makes before it stores a function, in this order, reporting the first
/// failure: `name` is a full function name (2.3, `E_CANON_NAME`); `descriptor_json` is a
/// function descriptor (section 7, with the codes of [`FunctionDescriptor::from_json`]); and
/// a function under a rooted namespace names no function under an unrooted one in its
/// `inputs`, at the first such input in `inputs` order (`E_UNROOTED_INPUT`, 2.5). An unrooted
/// function may read both. Formula descriptors' own define-time rules (15.6) are not checked
/// here. Returns the descriptor, whose canonical bytes and hash are the vector's outputs.
pub fn check_define(name: &str, descriptor_json: &[u8]) -> Result<FunctionDescriptor> {
    lexical::check_function_name(name, "$.name")?;
    let descriptor = FunctionDescriptor::from_json(descriptor_json)?;
    if !lexical::is_unrooted(name) {
        if let Some(i) = descriptor.inputs.iter().position(|input| lexical::is_unrooted(input)) {
            return err(
                ErrorCode::UnrootedInput,
                &index("$.inputs", i),
                format!("the rooted function {name:?} reads the unrooted function {:?}", descriptor.inputs[i]),
            );
        }
    }
    Ok(descriptor)
}

/// A stored value against its function's declared return (8.1, "A value is of its function's type"; provisional, the
/// class layer): what a mesh asks before it records, imports or serves the value. Its type is the declared one, with no
/// widening (an integer is not a number here), else `E_RETURN_TYPE`; and where the return declares `classes`, it is the
/// key encoding (16.5) of an object of one of them, by its text, else `E_KEY_ENCODING`. That the object exists is not
/// checked. The error names the declared and the given type; the caller names the cell.
pub fn check_return_value(function: &FunctionDescriptor, value: &Scalar) -> Result<()> {
    let declared = function.signature.returns.ty;
    if value.ty() != declared {
        return err(
            ErrorCode::ReturnType,
            "$.value",
            format!("the function returns {}, and the value is of type {}", declared.as_str(), value.ty().as_str()),
        );
    }
    let Some(classes) = &function.returns_classes else { return Ok(()) };
    match parse_object_key(value.lexical()) {
        Ok(key) if classes.contains(&key.class) => Ok(()),
        Ok(key) => err(
            ErrorCode::KeyEncoding,
            "$.value",
            format!("the value is the key of an object of {}, not of {}", key.class, classes.join(" or ")),
        ),
        Err(e) => err(
            ErrorCode::KeyEncoding,
            "$.value",
            format!("the value is not the key of an object of {}: {}", classes.join(" or "), e.detail()),
        ),
    }
}
