fn main() {
    if cfg!(target_os = "windows") {
        embed_resource::compile("../../icon/chat-server-rs.ico", std::iter::empty::<&str>());
    }
}
