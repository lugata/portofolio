use proa::md_sync;
use proa::{MdRenderSync, WebContext, WriteBuf, WriteError};

use super::Card;

impl<L: proa::DataLoader, B: WriteBuf> MdRenderSync<L, B> for Card {
    fn render_md(self, cx: &mut WebContext<L, B>) -> Result<(), WriteError> {
        md_sync! { r###"
            {self.eyebrow}

            ## {self.title}

            {self.body}"###
        }
        .render_md(cx)
    }
}
