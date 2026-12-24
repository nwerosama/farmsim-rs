use {
  serde::{
    Deserialize,
    Serialize
  },
  std::num::{
    NonZeroI8,
    NonZeroUsize
  }
};

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename = "gameserver")]
pub struct DedicatedServerConfig {
  pub settings: DedicatedServerSettings,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub mods:     Option<DedicatedServerMods>
}

#[derive(Clone, Deserialize, Serialize)]
pub struct DedicatedServerSettings {
  /// Server name, e.g. `Dedi Server`
  pub game_name:           Box<str>,
  /// Password to log in as admin in-game with
  pub admin_password:      Box<str>,
  /// Password to join the server with
  pub game_password:       Box<str>,
  /// Active savegame index from 1 to 20
  pub savegame_index:      NonZeroI8,
  /// Max number of concurrent players allowed on server
  ///
  /// This also affects the max number of simultaneous AI workers which,
  /// according to testing in FS22, appears to be clamped between 4 and 10.
  ///
  /// *For example, an 8-slot server allows up to 8 workers, while a server with
  /// 10 or more slots remains limited to 10 workers.*
  pub max_player:          NonZeroI8,
  /// UDP port to listen for game traffic, e.g. `10823`
  pub port:                NonZeroUsize,
  /// Server language which is displayed in discovery list
  pub language:            Box<str>,
  /// Interval between autosaves, in minutes
  pub auto_save_interval:  f32,
  /// Interval between updates to `gameStats.xml`, in seconds
  pub stats_interval:      f32,
  /// Whether to use UPnP (Universal Plug-and-Play) to automatically configure
  /// port forwarding on compatible routers
  ///
  /// This option is no longer available in Farming Simulator 25
  #[cfg(feature = "fs22")]
  #[serde(default)]
  pub use_upnp:            bool,
  /// When enabled, it will allow console players to see the server in discovery
  /// list and join it.
  pub crossplay_allowed:   bool,
  /// Initial farm balance for each newly created farms when starting the new
  /// savegame, defaults to `0` on existing savegames after first-save
  #[cfg(feature = "fs25")]
  #[serde(default, rename = "initialMoney")]
  pub initial_money:       i64,
  /// Initial farm loan for each newly created farms when starting the new
  /// savegame, defaults to `0` on existing savegames after first-save
  #[cfg(feature = "fs25")]
  #[serde(default, rename = "initialLoan")]
  pub initial_loan:        i64,
  /// Economic difficulty of the savegame, affecting prices, income stream and
  /// other factors
  ///
  /// In Farming Simulator 22, this field is referenced internally as
  /// `difficulty`
  #[serde(rename = "economicDifficulty", alias = "difficulty")]
  pub economic_difficulty: NonZeroI8,
  /// Controls whether to pause game when last player leaves the server
  pub pause_game_if_empty: i8,
  /// Internal identifier of active savegame map, e.g. `SampleModMap` or `MapUS`
  #[serde(rename = "mapID")]
  pub map_id:              Box<str>,
  /// Filename of active savegame map, uses mod name (f.e.
  /// `FS25_Glenleathann_Multifruit.zip`) if it's a mod map else `default` for
  /// basegame map
  #[serde(rename = "mapFilename")]
  pub map_filename:        Box<str>
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DedicatedServerMods {
  #[serde(default, rename = "mod")]
  pub mods: Vec<DedicatedServerMod>
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DedicatedServerMod {
  /// Internal filename of enabled mod or DLC, excluding extension (f.e
  /// `FS25_Glenleathann_Multifruit`)
  #[serde(rename = "@filename")]
  pub filename: Box<str>,
  /// Whether the entry is a DLC instead of a mod, (f.e `true` for DLCs like
  /// `emergencyPack`)
  #[serde(rename = "@isDlc")]
  pub is_dlc:   bool
}
