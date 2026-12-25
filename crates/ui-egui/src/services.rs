/// The browser-owned connection to the presenter window.
#[derive(Default)]
pub struct Services {
    /// Presenter popup link; absent on native hosts.
    pub presenter: Option<Box<dyn craft::web_host::link::WindowLink>>,
    /// The network for live sessions (Review › Live Session); `None` hides the feature.
    pub live_net: Option<Box<dyn crate::live::LiveNet>>,
}
