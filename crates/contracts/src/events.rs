#![allow(clippy::redundant_closure_call)]
#![allow(clippy::needless_lifetimes)]
#![allow(clippy::match_single_binding)]
#![allow(clippy::clone_on_copy)]

#[doc = "`Color`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum Color {
    #[serde(rename = "white")]
    White,
    #[serde(rename = "black")]
    Black,
}
impl ::std::fmt::Display for Color {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::White => f.write_str("white"),
            Self::Black => f.write_str("black"),
        }
    }
}
impl ::std::str::FromStr for Color {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "white" => Ok(Self::White),
            "black" => Ok(Self::Black),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Color {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Color {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`Contracts`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct Contracts {
    #[serde(
        rename = "engineRequest",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub engine_request: ::std::option::Option<NatsBotRequestEvent>,
    #[serde(
        rename = "engineResponse",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub engine_response: ::std::option::Option<NatsBotResponseEvent>,
}
impl Contracts {
    pub fn builder() -> builder::Contracts {
        Default::default()
    }
}
#[doc = "Оценка шахматной позиции, возвращаемая движком."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(tag = "type", content = "value")]
pub enum Eval {
    #[doc = "Cp\n\nОценка в сантипешках (150 = перевес белых в 1.5 пешки)."]
    #[serde(rename = "cp")]
    Cp(i32),
    #[doc = "Mate\n\nФорсированный мат через указанное количество ходов."]
    #[serde(rename = "mate")]
    Mate(i32),
}
#[doc = "Снапшот всей доски в FEN"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Fen(::std::string::String);
impl ::std::ops::Deref for Fen {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Fen> for ::std::string::String {
    fn from(value: Fen) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for Fen {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for Fen {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Fen {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for Fen {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(::std::string::String::deserialize(deserializer)?)
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "Идентификатор партии"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct GameId(::std::string::String);
impl ::std::ops::Deref for GameId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<GameId> for ::std::string::String {
    fn from(value: GameId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for GameId {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for GameId {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for GameId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for GameId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(::std::string::String::deserialize(deserializer)?)
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`NatsBotRequestEvent`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct NatsBotRequestEvent {
    pub color: Color,
    #[doc = "Снапшот всей доски в FEN"]
    pub fen: Fen,
    #[serde(rename = "gameId")]
    pub game_id: GameId,
    #[doc = "История ходов в UCI формате"]
    pub history: ::std::vec::Vec<UciMove>,
    pub version: i64,
}
impl NatsBotRequestEvent {
    pub fn builder() -> builder::NatsBotRequestEvent {
        Default::default()
    }
}
#[doc = "`NatsBotResponseEvent`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(tag = "status")]
pub enum NatsBotResponseEvent {
    #[doc = "Ok"]
    #[serde(rename = "ok")]
    Ok {
        eval: Eval,
        #[serde(rename = "gameId")]
        game_id: GameId,
        uci: UciMove,
        #[doc = "Возвращается тем же, что пришёл в запросе"]
        version: i64,
    },
    #[doc = "Error"]
    #[serde(rename = "error")]
    Error {
        error: ::std::string::String,
        #[serde(rename = "gameId")]
        game_id: GameId,
        #[doc = "Возвращается тем же, что пришёл в запросе"]
        version: i64,
    },
}
#[doc = "Ход в формате UCI: клетка откуда, клетка куда, опционально фигура превращения (e2e4, e7e8q)"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct UciMove(::std::string::String);
impl ::std::ops::Deref for UciMove {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<UciMove> for ::std::string::String {
    fn from(value: UciMove) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for UciMove {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for UciMove {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| {
                ::regress::Regex::with_flags("^[a-h][1-8][a-h][1-8][qrbn]?$", "u").unwrap()
            });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-h][1-8][a-h][1-8][qrbn]?$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UciMove {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for UciMove {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(::std::string::String::deserialize(deserializer)?)
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Contracts {
        engine_request: ::std::result::Result<
            ::std::option::Option<super::NatsBotRequestEvent>,
            ::std::string::String,
        >,
        engine_response: ::std::result::Result<
            ::std::option::Option<super::NatsBotResponseEvent>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Contracts {
        fn default() -> Self {
            Self {
                engine_request: Ok(Default::default()),
                engine_response: Ok(Default::default()),
            }
        }
    }
    impl Contracts {
        pub fn engine_request<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NatsBotRequestEvent>>,
            T::Error: ::std::fmt::Display,
        {
            self.engine_request = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for engine_request: {e}"));
            self
        }
        pub fn engine_response<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NatsBotResponseEvent>>,
            T::Error: ::std::fmt::Display,
        {
            self.engine_response = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for engine_response: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Contracts> for super::Contracts {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Contracts,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                engine_request: value.engine_request?,
                engine_response: value.engine_response?,
            })
        }
    }
    impl ::std::convert::From<super::Contracts> for Contracts {
        fn from(value: super::Contracts) -> Self {
            Self {
                engine_request: Ok(value.engine_request),
                engine_response: Ok(value.engine_response),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NatsBotRequestEvent {
        color: ::std::result::Result<super::Color, ::std::string::String>,
        fen: ::std::result::Result<super::Fen, ::std::string::String>,
        game_id: ::std::result::Result<super::GameId, ::std::string::String>,
        history: ::std::result::Result<::std::vec::Vec<super::UciMove>, ::std::string::String>,
        version: ::std::result::Result<i64, ::std::string::String>,
    }
    impl ::std::default::Default for NatsBotRequestEvent {
        fn default() -> Self {
            Self {
                color: Err("no value supplied for color".to_string()),
                fen: Err("no value supplied for fen".to_string()),
                game_id: Err("no value supplied for game_id".to_string()),
                history: Err("no value supplied for history".to_string()),
                version: Err("no value supplied for version".to_string()),
            }
        }
    }
    impl NatsBotRequestEvent {
        pub fn color<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Color>,
            T::Error: ::std::fmt::Display,
        {
            self.color = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for color: {e}"));
            self
        }
        pub fn fen<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::Fen>,
            T::Error: ::std::fmt::Display,
        {
            self.fen = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for fen: {e}"));
            self
        }
        pub fn game_id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::GameId>,
            T::Error: ::std::fmt::Display,
        {
            self.game_id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for game_id: {e}"));
            self
        }
        pub fn history<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::UciMove>>,
            T::Error: ::std::fmt::Display,
        {
            self.history = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for history: {e}"));
            self
        }
        pub fn version<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<i64>,
            T::Error: ::std::fmt::Display,
        {
            self.version = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for version: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NatsBotRequestEvent> for super::NatsBotRequestEvent {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NatsBotRequestEvent,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                color: value.color?,
                fen: value.fen?,
                game_id: value.game_id?,
                history: value.history?,
                version: value.version?,
            })
        }
    }
    impl ::std::convert::From<super::NatsBotRequestEvent> for NatsBotRequestEvent {
        fn from(value: super::NatsBotRequestEvent) -> Self {
            Self {
                color: Ok(value.color),
                fen: Ok(value.fen),
                game_id: Ok(value.game_id),
                history: Ok(value.history),
                version: Ok(value.version),
            }
        }
    }
}
#[doc = " Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
