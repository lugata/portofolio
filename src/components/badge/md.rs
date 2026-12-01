use proa::{MdRenderSync, WebContext, WriteBuf, WriteError};

use super::Badge;

impl<L: proa::DataLoader, B: WriteBuf> MdRenderSync<L, B> for Badge {
    fn render_md(self, cx: &mut WebContext<L, B>) -> Result<(), WriteError> {
        proa::MdRenderSync::render_md(self.label, cx)
    }
}
