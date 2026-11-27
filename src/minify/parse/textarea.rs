use crate::ast::NodeData;
use crate::ast::RcdataContentType;
use crate::entity::decode::decode_entities;
use crate::parse::Code;
use crate::parse::content::ParsedContent;
use crate::tag::TAG_TEXTAREA_END;

pub fn parse_textarea_content(code: &mut Code) -> ParsedContent {
    let (len, closing_tag_omitted) = code.raw_text_extent(&TAG_TEXTAREA_END);
    ParsedContent {
        closing_tag_omitted,
        children: vec![NodeData::RcdataContent {
            typ: RcdataContentType::Textarea,
            text: decode_entities(code.slice_and_shift(len), false),
        }],
    }
}
