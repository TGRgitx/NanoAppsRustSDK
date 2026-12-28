use crate::hb_trace_log;

pub(crate) const WARNING_RTC_SET_WRONG_DATE: u32 = 0x00050001;
pub(crate) const WARNING_RTC_SET_WRONG_TIME: u32 = 0x00050002;
pub(crate) const ERROR_RTC_TMGR_ISNULL: u32 = 0x00050003;

pub(crate) const WARNING_DRAW_CHAR_SCALE_EQ_0: u32 = 0x00060001;
pub(crate) const WARNING_DRAW_CHAR_CHAR_NOT_EXIST_IN_CHARMAP: u32 = 0x00060002;

pub(crate) const WARNING_DRAW_DIGIT_DIGIT_MORE_THAN_15: u32 = 0x00070001;
pub(crate) const WARNING_DRAW_UINT_NDIGITS_EQ_0: u32 = 0x00070002;
pub(crate) const WARNING_DRAW_UINT_NDIGITS_MORE_THAN_10: u32 = 0x00070003;

pub(crate) fn hb_warn(v1: u32, v2: u32) {
    hb_trace_log!("RUSTRUNW", v1, v2);
}
pub(crate) fn hb_exception(v1: u32, v2: u32) {
    hb_trace_log!("RUSTRUNE", v1, v2);
}