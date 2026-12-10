use typify::import_types;
import_types!(
    schema = "../../contracts/dist/all.schema.json",
    derives = [schemars::JsonSchema],
);
