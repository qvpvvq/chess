use chess_contracts::{Color, Eval, NatsBotRequestEvent, NatsBotResponseEvent};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

/// Парсится, и обратная сериализация даёт тот же JSON (формат на проводе не уехал).
fn roundtrip<T: DeserializeOwned + Serialize>(v: Value) {
    let parsed: T = serde_json::from_value(v.clone())
        .unwrap_or_else(|e| panic!("не распарсилось {v}: {e}"));
    assert_eq!(serde_json::to_value(&parsed).unwrap(), v);
}

/// Должно отвергаться.
fn rejected<T: DeserializeOwned>(v: Value) {
    assert!(
        serde_json::from_value::<T>(v.clone()).is_err(),
        "должно было упасть, но прошло: {v}"
    );
}

fn req() -> Value {
    json!({
        "gameId": "test-002",
        "version": 1,
        "fen": "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "color": "white",
        "history": ["e2e4", "e7e5", "e7e8q"]
    })
}

fn ok_resp() -> Value {
    json!({
        "status": "ok", "gameId": "g1", "version": 3,
        "uci": "e7e5", "eval": {"type": "cp", "value": 34}
    })
}

fn err_resp() -> Value {
    json!({"status": "error", "gameId": "g1", "version": 3, "error": "boom"})
}

/// Копия объекта с заменённым полем.
fn with(mut v: Value, k: &str, new: Value) -> Value {
    v[k] = new;
    v
}

/// Копия объекта без поля.
fn without(mut v: Value, k: &str) -> Value {
    v.as_object_mut().unwrap().remove(k);
    v
}

// ---------- Color ----------

#[test]
fn color() {
    roundtrip::<Color>(json!("white"));
    roundtrip::<Color>(json!("black"));
    for bad in ["White", "BLACK", "red", ""] {
        rejected::<Color>(json!(bad));
    }
    assert_eq!(Color::White.to_string(), "white");
}

// ---------- Eval ----------

#[test]
fn eval() {
    for v in [
        json!({"type": "cp", "value": 34}),
        json!({"type": "cp", "value": -150}),
        json!({"type": "mate", "value": 2}),
        json!({"type": "mate", "value": -3}),
    ] {
        roundtrip::<Eval>(v);
    }
    rejected::<Eval>(json!({"type": "foo", "value": 1}));
    rejected::<Eval>(json!({"type": "cp"}));
    rejected::<Eval>(json!({"type": "cp", "value": "34"}));
    rejected::<Eval>(json!({"type": "cp", "value": 1.5}));
}

// ---------- Request ----------

#[test]
fn request_valid() {
    roundtrip::<NatsBotRequestEvent>(req());
    roundtrip::<NatsBotRequestEvent>(with(req(), "history", json!([])));
    roundtrip::<NatsBotRequestEvent>(with(req(), "color", json!("black")));
}

#[test]
fn request_missing_fields() {
    for f in ["gameId", "version", "fen", "color", "history"] {
        rejected::<NatsBotRequestEvent>(without(req(), f));
    }
}

#[test]
fn request_invalid_values() {
    let cases = [
        ("gameId", json!("")),
        ("gameId", json!(123)),
        ("fen", json!("")),
        ("fen", json!(null)),
        ("version", json!("1")),
        ("version", json!(1.5)),
        ("color", json!("White")),
        ("color", json!("red")),
        ("history", json!("e2e4")),
        ("history", json!(["e2e9"])),     // горизонтали 9 нет
        ("history", json!(["i2k9"])),
        ("history", json!(["E2E4"])),     // регистр
        ("history", json!(["e2e4e5"])),   // длинный
        ("history", json!(["e7e8x"])),    // нет такой фигуры
        ("history", json!(["0000"])),     // нулевой ход
        ("history", json!(["e2e4", ""])),
    ];
    for (field, val) in cases {
        rejected::<NatsBotRequestEvent>(with(req(), field, val));
    }
}

// ---------- Response ----------

#[test]
fn response_valid() {
    roundtrip::<NatsBotResponseEvent>(ok_resp());
    roundtrip::<NatsBotResponseEvent>(err_resp());

    let ok: NatsBotResponseEvent = serde_json::from_value(ok_resp()).unwrap();
    assert!(matches!(ok, NatsBotResponseEvent::Ok { .. }));
    let er: NatsBotResponseEvent = serde_json::from_value(err_resp()).unwrap();
    assert!(matches!(er, NatsBotResponseEvent::Error { .. }));
}

#[test]
fn response_invalid() {
    // нет дискриминатора / неизвестный статус
    rejected::<NatsBotResponseEvent>(without(ok_resp(), "status"));
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "status", json!("maybe")));
    // статус не совпадает с набором полей
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "status", json!("error")));
    // обязательные поля ok
    for f in ["gameId", "version", "uci", "eval"] {
        rejected::<NatsBotResponseEvent>(without(ok_resp(), f));
    }
    // обязательные поля error
    for f in ["gameId", "version", "error"] {
        rejected::<NatsBotResponseEvent>(without(err_resp(), f));
    }
    // невалидные значения
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "uci", json!("e2e9")));
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "uci", json!("(none)")));
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "gameId", json!("")));
    rejected::<NatsBotResponseEvent>(with(ok_resp(), "eval", json!({"type": "x", "value": 1})));
}