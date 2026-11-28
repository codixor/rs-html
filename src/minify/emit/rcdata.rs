use crate::Cfg;
use crate::ast::RcdataContentType;
use crate::entity::encode::encode_entities;
use crate::tag::TAG_TEXTAREA_END;
use crate::tag::TAG_TITLE_END;

pub fn minify_rcdata(cfg: &Cfg, out: &mut Vec<u8>, typ: RcdataContentType, text: &[u8]) {
    // Encode entities, since they're still decoded by the browser.
    let html = encode_entities(text, false);

    // Since the text has been decoded, there may be unintentional matches to end tags that we must escape.
    let end_tag = match typ {
        RcdataContentType::Textarea => &*TAG_TEXTAREA_END,
        RcdataContentType::Title => &*TAG_TITLE_END,
    };
    let mut start = 0;
    for matched in end_tag.find_iter(&html) {
        out.extend_from_slice(&html[start..matched.start()]);
        out.extend_from_slice(if cfg.allow_optimal_entities {
            b"&LT"
        } else {
            b"&lt;"
        });
        start = matched.start() + 1;
    }
    out.extend_from_slice(&html[start..]);
}
