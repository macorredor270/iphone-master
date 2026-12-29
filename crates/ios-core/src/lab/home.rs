//! The icons of the home screen: where they are, moving them, and saved layouts.

use idevice::services::springboardservices::SpringBoardServicesClient;
use idevice::IdeviceService;
use plist::Value as Plist;
use serde_json::{json, Value};

use super::{apps, data_dir, disk, failed, provider, Result};
use crate::IosError;

const VERSION: &str = "2";

fn invalid(what: &str) -> IosError {
    IosError::Protocol(format!("Pantalla de inicio: {what}"))
}

async fn springboard(udid: &str) -> Result<SpringBoardServicesClient> {
    SpringBoardServicesClient::connect(&provider(udid).await?)
        .await
        .map_err(failed("Pantalla de inicio"))
}

async fn state(client: &mut SpringBoardServicesClient) -> Result<Plist> {
    client
        .get_icon_state(Some(VERSION))
        .await
        .map_err(failed("Pantalla de inicio"))
}

fn saved(udid: &str) -> Result<Vec<String>> {
    let mut files: Vec<String> = std::fs::read_dir(data_dir("layouts")?.join(udid))
        .into_iter()
        .flatten()
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    Ok(files)
}

fn store(udid: &str, state: &Plist) -> Result<()> {
    let dir = data_dir("layouts")?.join(udid);
    std::fs::create_dir_all(&dir).map_err(disk)?;
    let name = chrono::Local::now().format("%Y-%m-%d %H.%M.%S.plist");
    state
        .to_file_xml(dir.join(name.to_string()))
        .map_err(|e| invalid(&e.to_string()))
}

/// Page 0 is the dock.
fn describe(udid: &str, state: &Plist) -> Result<Value> {
    let pages = state.as_array().ok_or_else(|| invalid("formato nuevo"))?;
    let pages: Vec<Value> = pages
        .iter()
        .map(|page| page.as_array().into_iter().flatten().map(icon).collect())
        .collect();
    Ok(json!({ "pages": pages, "saved": saved(udid)? }))
}

fn icon(item: &Plist) -> Value {
    let field = |key: &str| {
        let value = item.as_dictionary().and_then(|d| d.get(key));
        value.and_then(Plist::as_string).unwrap_or_default()
    };
    let folder = item.as_dictionary().and_then(|d| d.get("iconLists"));
    let count: usize = folder
        .and_then(Plist::as_array)
        .into_iter()
        .flatten()
        .filter_map(Plist::as_array)
        .map(Vec::len)
        .sum();
    let id = match field("bundleIdentifier") {
        "" => field("displayIdentifier"),
        id => id,
    };
    let picture = apps::icon_path(id).ok().filter(|path| path.exists());
    json!({
        "id": id,
        "icon": picture.unwrap_or_default(),
        "name": field("displayName"),
        "folder": folder.is_some(),
        "count": count,
        "widget": folder.is_none() && id.is_empty(),
    })
}

pub async fn read(udid: &str) -> Result<Value> {
    let state = state(&mut springboard(udid).await?).await?;
    describe(udid, &state)
}

/// Moves one icon. The first change ever saves the original layout.
pub async fn rearrange(udid: &str, args: &Value) -> Result<Value> {
    let mut client = springboard(udid).await?;
    let mut layout = state(&mut client).await?;
    if saved(udid)?.is_empty() {
        store(udid, &layout)?;
    }
    move_icon(&mut layout, args)?;
    apply(udid, layout).await
}

fn move_icon(layout: &mut Plist, args: &Value) -> Result<()> {
    let place = |key: &str| {
        let at = |i: usize| args[key][i].as_u64().map(|n| n as usize);
        at(0)
            .zip(at(1))
            .ok_or_else(|| invalid("posición no válida"))
    };
    let ((page, index), (to_page, to_index)) = (place("from")?, place("to")?);
    let pages = layout
        .as_array_mut()
        .ok_or_else(|| invalid("formato nuevo"))?;
    if to_page >= pages.len() {
        return Err(invalid("esa página no existe"));
    }
    let source = pages.get_mut(page).and_then(Plist::as_array_mut);
    let source = source
        .filter(|icons| {
            let current = icons.get(index).map(icon);
            current.is_some_and(|i| i["id"] == args["id"] && i["name"] == args["name"])
        })
        .ok_or_else(|| invalid("ha cambiado en el iPhone; vuelve a cargarla"))?;
    let moved = source.remove(index);
    let target = pages[to_page]
        .as_array_mut()
        .ok_or_else(|| invalid("formato nuevo"))?;
    target.insert(to_index.min(target.len()), moved);
    Ok(())
}

/// The phone never answers this order, so a new connection asks for the result.
async fn apply(udid: &str, layout: Plist) -> Result<Value> {
    let mut client = springboard(udid).await?;
    client
        .set_icon_state(layout)
        .await
        .map_err(failed("Pantalla de inicio"))?;
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    read(udid).await
}

pub async fn save(udid: &str) -> Result<Value> {
    let state = state(&mut springboard(udid).await?).await?;
    store(udid, &state)?;
    describe(udid, &state)
}

/// Puts back a saved layout, after saving the current one.
pub async fn restore(udid: &str, file: &str) -> Result<Value> {
    if !saved(udid)?.iter().any(|f| f == file) {
        return Err(invalid("esa copia no existe"));
    }
    let layout = Plist::from_file(data_dir("layouts")?.join(udid).join(file))
        .map_err(|e| invalid(&e.to_string()))?;
    store(udid, &state(&mut springboard(udid).await?).await?)?;
    apply(udid, layout).await
}

#[cfg(test)]
mod tests {
    use super::super::to_plist;
    use super::*;

    #[test]
    fn moves_an_icon_between_pages() {
        let app = |id: &str| to_plist(json!({ "displayIdentifier": id, "displayName": id }));
        let mut layout = Plist::Array(vec![
            Plist::Array(vec![app("dock")]),
            Plist::Array(vec![app("a"), app("b")]),
        ]);
        let order = json!({ "id": "a", "name": "a", "from": [1, 0], "to": [0, 9] });
        move_icon(&mut layout, &order).unwrap();
        let names = |page: usize| -> Vec<Value> {
            let icons = layout.as_array().unwrap()[page].as_array().unwrap();
            icons.iter().map(|i| icon(i)["id"].clone()).collect()
        };
        assert_eq!(names(0), ["dock", "a"]);
        assert_eq!(names(1), ["b"]);
        let before = layout.clone();
        assert!(move_icon(&mut layout, &order).is_err());
        assert_eq!(layout, before);
    }
}
