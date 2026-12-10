use typify::import_types;
pub mod errors;
import_types!(
    schema = "../../contracts/dist/all.schema.json",
    derives = [schemars::JsonSchema],
);
