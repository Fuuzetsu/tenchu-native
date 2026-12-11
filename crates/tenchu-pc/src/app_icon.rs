pub(crate) fn window_attributes() -> winit::window::WindowAttributes {
    let attributes = winit::window::Window::default_attributes();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        let image = crate::visuals::pack::decode_png(include_bytes!(concat!(
            env!("TENCHU_ICON_DIR"),
            "/icon-256.png"
        )))
        .expect("embedded application icon");
        let icon = winit::window::Icon::from_rgba(image.rgba, image.size[0], image.size[1])
            .expect("application icon dimensions");
        let attributes = attributes.with_window_icon(Some(icon.clone()));
        #[cfg(target_os = "windows")]
        let attributes = {
            use winit::platform::windows::WindowAttributesExtWindows;
            attributes.with_taskbar_icon(Some(icon))
        };
        attributes
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    attributes
}
