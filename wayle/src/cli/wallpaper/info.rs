use super::proxy::{connect, format_error};
use crate::cli::CliAction;

/// Executes the info command.
///
/// # Errors
///
/// Returns error if D-Bus connection fails.
pub async fn execute(monitor: Option<String>) -> CliAction {
    let (_connection, proxy) = connect().await?;

    let mut monitors = match monitor {
        Some(monitor) => vec![monitor],
        None => proxy
            .list_monitors()
            .await
            .map_err(|e| format_error("list monitors", e))?,
    };
   
    let cycling = proxy
        .get_is_cycling()
        .await
        .map_err(|e| format_error("get cycling state", e))?;

    monitors.sort();

    if monitors.is_empty() {
        println!("No monitors registered.");
    }

    for monitor in monitors {
        let wallpaper = proxy
            .wallpaper_for_monitor(monitor.clone())
            .await
            .map_err(|e| format_error("get wallpaper", e))?;

        let fit_mode = proxy
            .get_fit_mode(monitor.clone())
            .await
            .map_err(|e| format_error("get fit mode", e))?;

        println!("Wallpaper Information ({monitor})");
        println!("-----------------------------");

        if wallpaper.is_empty() {
            println!("Current:    (none)");
        } 
        else {
            println!("Current:    {wallpaper}");
        }

        println!("Fit Mode:   {fit_mode}");
    }

    println!(
        "Cycling:    {}",
        if cycling { "active" } else { "inactive" }
    );

    Ok(())
}
