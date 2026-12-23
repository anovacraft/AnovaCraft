//! Opening a picture (PNG, JPEG, TIFF, BMP) as a table of pixels, with the
//! desktop's choices: grey or colour columns, the length of a pixel, and
//! for a picture larger than 1024 pixels on a side whether to shrink it,
//! cut out a part at full resolution or keep every pixel.

use std::path::Path;

use app_model::image_table::{
    ChannelChoice, DecodedImage, ImageOpenOptions, MAX_SIDE, SizeChoice, centred_crop, full_size_allowed, image_table,
};
use serde_json::{Value, json};

use super::super::{bad, table_json, text};
use crate::{AgentError, AgentResult, Session};

/// Longest side of the preview picture.
const THUMBNAIL_SIDE: u32 = 512;

fn decode(path: &Path) -> AgentResult<DecodedImage> {
    DecodedImage::open(path).map_err(|e| AgentError::Failed(format!("{}: {e}", path.display())))
}

/// `image_preview`: the picture's size and kind, what each size choice
/// makes, and a small copy to place a cut-out on.
pub(super) fn preview(args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let image = decode(path)?;
    let (w, h) = image.size();
    let reduced = image.plan(SizeChoice::Reduce).grid;
    let SizeChoice::Crop { left, top, width, height } = centred_crop(w, h) else {
        return Err(AgentError::Failed("the picture has no size".into()));
    };
    let (tw, th, rgba) = image.thumbnail(THUMBNAIL_SIDE);
    let png = stat_viz::bitmap::Bitmap { width: tw, height: th, rgba }.to_png();
    Ok(json!({
        "width": w,
        "height": h,
        "colour": image.is_colour(),
        "pixels": image.describe(),
        "large": w > MAX_SIDE || h > MAX_SIDE,
        "full_allowed": full_size_allowed(w, h),
        "reduced": [reduced.0, reduced.1],
        "crop": [left, top, width, height],
        "max_side": MAX_SIDE,
        "thumbnail": crate::base64(&png),
        "thumbnail_size": [tw, th],
    }))
}

/// The options the request names.
fn options(args: &Value) -> AgentResult<ImageOpenOptions> {
    let channels = match args.get("channels").and_then(Value::as_str).unwrap_or("grey") {
        "grey" => ChannelChoice::Grey,
        "rgb" => ChannelChoice::Rgb,
        other => return Err(bad(format!("unknown channels {other:?}"))),
    };
    let size = match args.get("size").and_then(Value::as_str).unwrap_or("reduce") {
        "reduce" => SizeChoice::Reduce,
        "full" => SizeChoice::Full,
        "crop" => {
            let c: Vec<usize> = args
                .get("crop")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_u64).filter_map(|v| usize::try_from(v).ok()).collect())
                .unwrap_or_default();
            let [left, top, width, height] = c[..] else {
                return Err(bad("`crop` is [left, top, width, height]"));
            };
            SizeChoice::Crop { left, top, width, height }
        }
        other => return Err(bad(format!("unknown size {other:?}"))),
    };
    let pixel_size = args.get("pixel_size").and_then(Value::as_f64).unwrap_or(1.0);
    Ok(ImageOpenOptions { channels, size, pixel_size })
}

/// `open_image`: the picture as a new table (with a note of what it was
/// made from).
pub(super) fn open(session: &mut Session, args: &Value) -> AgentResult<Value> {
    let path = Path::new(text(args, "path")?);
    let image = decode(path)?;
    let file = path.file_name().map_or_else(String::new, |f| f.to_string_lossy().into_owned());
    let name = app_model::file_formats::name_from_path(path);
    let (table, info) =
        image_table(&image, &name, &file, &options(args)?).map_err(|e| AgentError::Failed(e.to_string()))?;
    let id = session.add_project(app_model::Project {
        rows: stat_data::RowStateManager::new(table.n_rows()),
        table,
        reports: Vec::new(),
        origin: None,
        external: None,
        scripts: Vec::new(),
    });
    super::super::editing::mark_saved(session, std::slice::from_ref(&id));
    let doc = session.document(&id).ok_or_else(|| AgentError::Failed("the table did not open".into()))?;
    Ok(json!({ "tables": [table_json(session, doc)], "notes": [info.note()] }))
}
