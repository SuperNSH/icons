use nsh_core::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
mod raster;

#[derive(JsObject, Clone, Debug, Default)]
pub struct ExportJob {
    pub name: String,
    pub svg: String,
    pub size: u32,
    pub quality: u32,
    pub base: String,
}

#[class]
pub struct GalleryExport {}

#[class]
impl GalleryExport {
    pub fn new() -> GalleryExport {
        GalleryExport {}
    }

    pub async fn save(this: Instance<Self>, job: ExportJob) -> Result<bool, JsError> {
        let _ = this;
        save(job).await.map_err(JsError::Error)
    }
}

impl Default for GalleryExport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn save(_job: ExportJob) -> Result<bool, String> {
    Err("the web build saves through its page".to_owned())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn save(job: ExportJob) -> Result<bool, String> {
    let name = job.name.clone();
    let kind = raster::Kind::of(&name)?;
    let bytes = blocking(move || raster::encode(kind, &job))
        .await
        .map_err(|error| error.to_string())??;
    deliver(&name, kind, bytes).await
}

#[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
async fn deliver(name: &str, kind: raster::Kind, bytes: Vec<u8>) -> Result<bool, String> {
    let chosen = file_dialog()
        .file_name(name)
        .filter(nsh_core::file_dialog::FileFilter::new(
            kind.label(),
            [kind.extension()],
        ))
        .save_file()
        .await?;
    let Some(path) = chosen else {
        return Ok(false);
    };
    write(path, bytes).await?;
    Ok(true)
}

#[cfg(any(target_os = "ios", target_os = "android"))]
async fn deliver(name: &str, kind: raster::Kind, bytes: Vec<u8>) -> Result<bool, String> {
    let path = nsh_core::cache_dir()
        .ok_or("the app has no cache directory")?
        .join("export")
        .join(name);
    write(path.clone(), bytes).await?;
    let file = nsh_share::ShareFile {
        path: path.to_string_lossy().into_owned(),
        mime_type: Some(kind.mime().to_owned()),
    };
    let params = nsh_share::ShareParams {
        files: vec![file],
        ..nsh_share::ShareParams::default()
    };
    let result = nsh_share::Share::new()
        .share(params)
        .await
        .map_err(|error| error.to_string())?;
    Ok(result.status != nsh_share::ShareResultStatus::Dismissed)
}

#[cfg(not(target_arch = "wasm32"))]
async fn write(path: std::path::PathBuf, bytes: Vec<u8>) -> Result<(), String> {
    blocking(move || {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, bytes)
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())
}

#[native_module("gallery-export")]
fn native(registry: &mut Registry) {
    registry.class::<GalleryExport>();
}
