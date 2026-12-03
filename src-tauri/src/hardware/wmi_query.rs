//! WMI-Abfragen (nur Windows). Läuft in einem eigenen Thread, damit die
//! COM-Initialisierung nicht mit dem Apartment-Modell des Tauri-Runtimes kollidiert.

use serde::Deserialize;
use wmi::{COMLibrary, WMIConnection};

#[derive(Debug, Deserialize)]
pub struct Processor {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "NumberOfCores")]
    pub number_of_cores: Option<u32>,
    #[serde(rename = "MaxClockSpeed")]
    pub max_clock_speed: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct VideoController {
    #[serde(rename = "Name")]
    pub name: Option<String>,
    #[serde(rename = "PNPDeviceID")]
    pub pnp_device_id: Option<String>,
    #[serde(rename = "DriverVersion")]
    pub driver_version: Option<String>,
    #[serde(rename = "DriverDate")]
    pub driver_date: Option<String>,
    #[serde(rename = "AdapterRAM")]
    pub adapter_ram: Option<u32>,
    #[serde(rename = "CurrentHorizontalResolution")]
    pub current_horizontal_resolution: Option<u32>,
    #[serde(rename = "CurrentVerticalResolution")]
    pub current_vertical_resolution: Option<u32>,
    #[serde(rename = "CurrentRefreshRate")]
    pub current_refresh_rate: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct BaseBoard {
    #[serde(rename = "Manufacturer")]
    pub manufacturer: Option<String>,
    #[serde(rename = "Product")]
    pub product: Option<String>,
}

pub struct WmiResult {
    pub processor: Option<Processor>,
    pub video: Vec<VideoController>,
    pub board: Option<BaseBoard>,
}

pub fn query() -> Result<WmiResult, String> {
    std::thread::spawn(|| -> Result<WmiResult, String> {
        let com = COMLibrary::new().map_err(|e| e.to_string())?;
        let con = WMIConnection::new(com).map_err(|e| e.to_string())?;

        let processor = con
            .raw_query::<Processor>("SELECT Name, NumberOfCores, MaxClockSpeed FROM Win32_Processor")
            .map_err(|e| e.to_string())?
            .into_iter()
            .next();

        let video = con
            .raw_query::<VideoController>(
                "SELECT Name, PNPDeviceID, DriverVersion, DriverDate, AdapterRAM, \
                 CurrentHorizontalResolution, CurrentVerticalResolution, CurrentRefreshRate \
                 FROM Win32_VideoController",
            )
            .map_err(|e| e.to_string())?;

        // Mainboard ist optional – ein Fehler hier soll den Rest nicht verwerfen.
        let board = con
            .raw_query::<BaseBoard>("SELECT Manufacturer, Product FROM Win32_BaseBoard")
            .ok()
            .and_then(|v| v.into_iter().next());

        Ok(WmiResult { processor, video, board })
    })
    .join()
    .map_err(|_| "WMI-Thread ist abgestürzt".to_string())?
}
