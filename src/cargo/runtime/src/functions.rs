//! What an app can ask of the system, as `src/cargo/sdk/src/device.rs` names it.

use paperside_ui::canvas::{Canvas, Icon, Picture, Rect, Style};
use paperside_ui::wire::{SYSTEM, menu_from_wire};
use wasmi::errors::LinkerError;
use wasmi::{Caller, Error, Linker, Memory};

use crate::Host;

/// The longest text that an app draws and the largest file that it keeps.
const TEXT: u32 = 16 * 1024;
const FILE: u32 = 256 * 1024;

type App<'a, C> = Caller<'a, Host<C>>;

/// Apps count in `i32`. What is far outside of the screen stays outside of it.
fn short(value: i32) -> i16 {
    value.clamp(i16::MIN.into(), i16::MAX.into()) as i16
}
fn byte(value: i32) -> u8 {
    value.clamp(0, u8::MAX.into()) as u8
}
fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    // Half of the largest number, so that the edges can be added up.
    let fit = |value: i32| short(value.clamp(-8192, 8192));
    Rect::new(fit(x), fit(y), fit(width), fit(height))
}

fn memory<C: 'static>(app: &App<C>) -> Result<Memory, Error> {
    app.get_export("memory").and_then(|part| part.into_memory()).ok_or_else(|| Error::new("the app has no memory"))
}

fn bytes<C: 'static>(app: &App<C>, at: u32, length: u32, most: u32) -> Result<Vec<u8>, Error> {
    if length > most {
        return Err(Error::new("the app passes too much at once"));
    }
    let memory = memory(app)?.data(app);
    let part = memory.get(at as usize..).and_then(|rest| rest.get(..length as usize));
    part.map(Vec::from).ok_or_else(|| Error::new("the app passes memory that it does not have"))
}

fn string<C: 'static>(app: &App<C>, at: u32, length: u32) -> Result<String, Error> {
    Ok(String::from_utf8_lossy(&bytes(app, at, length, TEXT)?).into_owned())
}

/// Writes as much as there is room for, and returns how much there is.
fn give<C: 'static>(app: &mut App<C>, value: Option<Vec<u8>>, to: u32, room: u32) -> Result<i32, Error> {
    let Some(value) = value else { return Ok(-1) };
    let count = value.len().min(room as usize);
    memory(app)?.write(app, to as usize, &value[..count])?;
    Ok(i32::try_from(value.len()).unwrap_or(-1))
}

fn canvas<'a, C: 'static>(app: &'a mut App<C>) -> Result<&'a mut C, Error> {
    app.data_mut().canvas.as_mut().ok_or_else(|| Error::new("the app draws when it is not asked to"))
}

/// The folder of an app is flat, and nothing in it is hidden.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('.')
        && !name.contains(|letter: char| letter.is_control() || r#"/\:*?"<>|"#.contains(letter))
}

pub fn define<C: Canvas + 'static>(linker: &mut Linker<Host<C>>) -> Result<(), LinkerError> {
    linker
        .func_wrap(
            SYSTEM,
            "text",
            |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, at: u32, length: u32, style: i32| {
                let text = string(&app, at, length)?;
                canvas(&mut app)?.text(rect(x, y, width, height), &text, Style::from_wire(style));
                Ok::<_, Error>(())
            },
        )?
        .func_wrap(SYSTEM, "text_height", |mut app: App<C>, at: u32, length: u32, style: i32, width: i32| {
            let text = string(&app, at, length)?;
            let width = short(width.max(1));
            Ok::<i32, Error>(canvas(&mut app)?.text_height(&text, Style::from_wire(style), width).into())
        })?
        .func_wrap(SYSTEM, "text_width", |mut app: App<C>, at: u32, length: u32, style: i32| {
            let text = string(&app, at, length)?;
            Ok::<i32, Error>(canvas(&mut app)?.text_width(&text, Style::from_wire(style)).into())
        })?
        .func_wrap(
            SYSTEM,
            "stroke",
            |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, line: i32, radius: i32| {
                canvas(&mut app)?.stroke(rect(x, y, width, height), byte(line), byte(radius));
                Ok::<_, Error>(())
            },
        )?
        .func_wrap(SYSTEM, "fill", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, radius: i32| {
            canvas(&mut app)?.fill(rect(x, y, width, height), byte(radius));
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "clear", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, radius: i32| {
            canvas(&mut app)?.clear(rect(x, y, width, height), byte(radius));
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "pattern", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32| {
            canvas(&mut app)?.pattern(rect(x, y, width, height));
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "icon", |mut app: App<C>, icon: i32, x: i32, y: i32, white: i32| {
            // One that this system does not have yet stays empty.
            if let Some(icon) = Icon::from_wire(icon) {
                canvas(&mut app)?.icon(icon, short(x), short(y), white != 0);
            }
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "picture", |mut app: App<C>, at: u32, x: i32, y: i32, white: i32| {
            let bytes = bytes(&app, at, size_of::<Picture>() as u32, TEXT)?;
            let mut picture = Picture::default();
            for (row, bytes) in picture.iter_mut().zip(bytes.as_chunks().0) {
                *row = u32::from_le_bytes(*bytes);
            }
            canvas(&mut app)?.picture(&picture, short(x), short(y), white != 0);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "code", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, at: u32, length: u32| {
            let text = string(&app, at, length)?;
            canvas(&mut app)?.code(rect(x, y, width, height), &text);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "touchable", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, value: u32| {
            canvas(&mut app)?.touchable(rect(x, y, width, height), value as usize);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "holdable", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, value: u32| {
            canvas(&mut app)?.holdable(rect(x, y, width, height), value as usize);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "slidable", |mut app: App<C>, x: i32, y: i32, width: i32, height: i32, value: u32| {
            canvas(&mut app)?.slidable(rect(x, y, width, height), value as usize);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "menu", |mut app: App<C>, at: u32, length: u32| {
            let items = menu_from_wire(&string(&app, at, length)?);
            canvas(&mut app)?.menu(&items);
            Ok::<_, Error>(())
        })?
        .func_wrap(SYSTEM, "files", |mut app: App<C>, to: u32, room: u32| {
            let names = app.data_mut().system.files().join("\n");
            give(&mut app, Some(names.into()), to, room)
        })?
        .func_wrap(SYSTEM, "read", |mut app: App<C>, at: u32, length: u32, to: u32, room: u32| {
            let name = string(&app, at, length)?;
            let value = if is_name(&name) { app.data_mut().system.read(&name) } else { None };
            give(&mut app, value, to, room)
        })?
        .func_wrap(SYSTEM, "write", |mut app: App<C>, at: u32, length: u32, from: u32, count: u32| {
            let name = string(&app, at, length)?;
            let value = bytes(&app, from, count, FILE)?;
            Ok::<i32, Error>((is_name(&name) && app.data_mut().system.write(&name, &value)).into())
        })?
        .func_wrap(SYSTEM, "remove", |mut app: App<C>, at: u32, length: u32| {
            let name = string(&app, at, length)?;
            Ok::<i32, Error>((is_name(&name) && app.data_mut().system.remove(&name)).into())
        })?
        .func_wrap(SYSTEM, "ask", |mut app: App<C>, at: u32, length: u32, from: u32, count: u32| {
            let (title, text) = (string(&app, at, length)?, string(&app, from, count)?);
            app.data_mut().system.ask(&title, &text);
            Ok::<_, Error>(())
        })?
        // It is asked for twice: how long it is, and then for the text itself. After that it is gone.
        .func_wrap(SYSTEM, "typed", |mut app: App<C>, to: u32, room: u32| {
            if app.data().typed.is_none() {
                app.data_mut().typed = app.data_mut().system.typed();
            }
            let text = if room > 0 { app.data_mut().typed.take() } else { app.data().typed.clone() };
            give(&mut app, text.map(String::into_bytes), to, room)
        })?
        .func_wrap(SYSTEM, "now", |mut app: App<C>, to: u32, room: u32| {
            let now = app.data_mut().system.now();
            give(&mut app, now.map(String::into_bytes), to, room)
        })?
        .func_wrap(SYSTEM, "close", |mut app: App<C>| app.data_mut().system.close())?;
    Ok(())
}
