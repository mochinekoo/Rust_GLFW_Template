use glfw::{Action, Context, Key};

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors)
        .expect("GLFWの初期化に失敗しました");

    let (mut window, events) =
        glfw.create_window(
            1280,
            720,
            "Game",
            glfw::WindowMode::Windowed).unwrap();

    window.make_current();
    window.set_key_polling(true);

    while !window.should_close() {
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                _ => {}
            }
        }

        window.swap_buffers();
    }
}
