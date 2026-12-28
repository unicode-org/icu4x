// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/DateFormatter.hpp>
#include <icu4x/DateFormatterGregorian.hpp>
#include <icu4x/DateTimeFieldNamesUnstable.hpp>
#include <icu4x/DateTimeFormatter.hpp>
#include <icu4x/DateTimeFormatterGregorian.hpp>
#include <icu4x/TimeFormatter.hpp>
#include <icu4x/ZonedDateFormatter.hpp>
#include <icu4x/ZonedTimeFormatter.hpp>
#include <icu4x/ZonedDateTimeFormatter.hpp>
#include <icu4x/TimeZoneFormatter.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>
#include <icu4x/TimeZoneInfo.hpp>
#include <icu4x/IanaParser.hpp>

#include <atomic>
#include <iostream>
#include <array>
#include <optional>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> locale = Locale::from_string("es").ok().value();
    std::cout << "Running test for locale " << locale->to_string() << std::endl;

    bool saw_unexpected_output = false;

    std::unique_ptr<IsoDate> date = IsoDate::create(2022, 7, 11).ok().value();
    std::unique_ptr<Time> time = Time::create(13, 06, 42, 0).ok().value();
    std::string out;

    std::unique_ptr<DateFormatter> fmt_d = DateFormatter::create_d(*locale.get(), DateTimeLength::Medium, std::nullopt).ok().value();
    out = fmt_d->format_iso(*date.get());
    std::cout << "Fieldset D: " << out;
    if (out != "11") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_md = DateFormatter::create_md(*locale.get(), DateTimeLength::Medium, std::nullopt).ok().value();
    out = fmt_md->format_iso(*date.get());
    std::cout << "Fieldset MD: " << out;
    if (out != "11 jul") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_ymd = DateFormatter::create_ymd(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymd->format_iso(*date.get());
    std::cout << "Fieldset YMD: " << out;
    if (out != "11 jul 2022") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_de = DateFormatter::create_de(*locale.get(), DateTimeLength::Medium, std::nullopt).ok().value();
    out = fmt_de->format_iso(*date.get());
    std::cout << "Fieldset DE: " << out;
    if (out != "lun 11") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_mde = DateFormatter::create_mde(*locale.get(), DateTimeLength::Medium, std::nullopt).ok().value();
    out = fmt_mde->format_iso(*date.get());
    std::cout << "Fieldset MDE: " << out;
    if (out != "lun, 11 jul") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_ymde = DateFormatter::create_ymde(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymde->format_iso(*date.get());
    std::cout << "Fieldset YMDE: " << out;
    if (out != "lun, 11 jul 2022") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_e = DateFormatter::create_e(*locale.get(), DateTimeLength::Medium).ok().value();
    out = fmt_e->format_iso(*date.get());
    std::cout << "Fieldset E: " << out;
    if (out != "lun") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_m = DateFormatter::create_m(*locale.get(), DateTimeLength::Medium, std::nullopt).ok().value();
    out = fmt_m->format_iso(*date.get());
    std::cout << "Fieldset M: " << out;
    if (out != "jul") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_ym = DateFormatter::create_ym(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
    out = fmt_ym->format_iso(*date.get());
    std::cout << "Fieldset YM: " << out;
    if (out != "jul 2022") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatter> fmt_y = DateFormatter::create_y(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
    out = fmt_y->format_iso(*date.get());
    std::cout << "Fieldset Y: " << out;
    if (out != "2022") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<TimeFormatter> fmt_t = TimeFormatter::create(*locale.get(), std::nullopt, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_t->format(*time.get());
    std::cout << "Fieldset T: " << out;
    if (out != "13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_dt = DateTimeFormatter::create_dt(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_dt->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset DT: " << out;
    if (out != "11, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_mdt = DateTimeFormatter::create_mdt(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_mdt->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset MDT: " << out;
    if (out != "11 jul, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_ymdt = DateTimeFormatter::create_ymdt(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymdt->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset YMDT: " << out;
    if (out != "11 jul 2022, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_det = DateTimeFormatter::create_det(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_det->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset DET: " << out;
    if (out != "lun 11, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_mdet = DateTimeFormatter::create_mdet(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_mdet->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset MDET: " << out;
    if (out != "lun, 11 jul, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_ymdet = DateTimeFormatter::create_ymdet(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymdet->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset YMDET: " << out;
    if (out != "lun, 11 jul 2022, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatter> fmt_et = DateTimeFormatter::create_et(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_et->format_iso(*date.get(), *time.get());
    std::cout << "Fieldset ET: " << out;
    if (out != "lun, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateFormatterGregorian> fmt_ymd_g = DateFormatterGregorian::create_ymd(*locale.get(), DateTimeLength::Long, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymd_g->format_iso(*date.get());
    std::cout << "Formatted value is " << out;
    if (out != "11 de julio de 2022") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<DateTimeFormatterGregorian> fmt_ymdt_g = DateTimeFormatterGregorian::create_ymdt(*locale.get(), DateTimeLength::Medium, TimePrecision::Minute, std::nullopt, std::nullopt).ok().value();
    out = fmt_ymdt_g->format_iso(*date.get(), *time.get());
    std::cout << "Formatted value is " << out;
    if (out != "11 jul 2022, 13:06") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<TimeZone> time_zone = TimeZone::create_from_iana_id("america/chicago");

    std::unique_ptr<UtcOffset> utc_offset = UtcOffset::from_string("-05:00").ok().value();
    if (utc_offset->seconds() != -18000) {
        std::cout << "UTC offset doesn't parse" << std::endl;
        return 1;
    }

    std::unique_ptr<TimeZoneInfo> time_zone_info = time_zone->with_offset(*utc_offset.get())->at_date_time_iso(*date.get(), *time.get());

    std::unique_ptr<TimeZoneFormatter> fmt_generic_short = TimeZoneFormatter::create_generic_short(*locale.get()).ok().value();
    out = fmt_generic_short->format(*time_zone_info.get()).ok().value();
    std::cout << "Fieldset Z Generic Short: " << out;
    if (out != "hora de Chicago") {
        // note: this falls back to Generic Location
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateFormatter> fmt_md_generic_short = ZonedDateFormatter::create_generic_short(*locale.get(), *fmt_md).ok().value();
    out = fmt_md_generic_short->format_iso(*date.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MD Generic Short: " << out;
    if (out != "11 jul hora de Chicago") {
        // note: this falls back to Generic Location
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedTimeFormatter> fmt_t_specific_short = ZonedTimeFormatter::create_specific_short(*locale.get(), std::nullopt, TimePrecision::Minute, std::nullopt).ok().value();
    out = fmt_t_specific_short->format(*time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset T Specific Short: " << out;
    if (out != "13:06 GMT-5") {
        // note: this falls back to Localized Offset
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_generic_short = ZonedDateTimeFormatter::create_generic_short(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_generic_short->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Generic Short: " << out;
    if (out != "11 jul, 13:06 hora de Chicago") {
        // note: this falls back to Generic Location
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    // Gregorian (Success)
    std::unique_ptr<Calendar> cal_greg = Calendar::create(CalendarKind::Gregorian);
    std::unique_ptr<Date> date_greg = Date::from_iso_in_calendar(2022, 7, 11, *cal_greg.get()).ok().value();
    out = fmt_mdt_generic_short->format_same_calendar(*date_greg.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Generic Short (Gregorian Same Calendar): " << out;
    if (out != "11 jul, 13:06 hora de Chicago") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    // Coptic (Fail)
    std::unique_ptr<Calendar> cal_coptic = Calendar::create(CalendarKind::Coptic);
    std::unique_ptr<Date> date_coptic = Date::from_iso_in_calendar(2022, 7, 11, *cal_coptic.get()).ok().value();
    auto result_coptic = fmt_mdt_generic_short->format_same_calendar(*date_coptic.get(), *time.get(), *time_zone_info.get());
    if (result_coptic.is_ok()) {
        std::cout << "Fieldset MDT Generic Short (Coptic Same Calendar): Unexpected success!" << std::endl;
        saw_unexpected_output = true;
    }

    // Iso (Fail)
    std::unique_ptr<Calendar> cal_iso = Calendar::create(CalendarKind::Iso);
    std::unique_ptr<Date> date_iso = Date::from_iso_in_calendar(2022, 7, 11, *cal_iso.get()).ok().value();
    auto result_iso = fmt_mdt_generic_short->format_same_calendar(*date_iso.get(), *time.get(), *time_zone_info.get());
    if (result_iso.is_ok()) {
        std::cout << "Fieldset MDT Generic Short (Iso Same Calendar): Unexpected success!" << std::endl;
        saw_unexpected_output = true;
    }

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_generic_long = ZonedDateTimeFormatter::create_generic_long(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_generic_long->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Generic Long: " << out;
    if (out != "11 jul, 13:06 hora central") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_specific_short = ZonedDateTimeFormatter::create_specific_short(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_specific_short->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Specific Short: " << out;
    if (out != "11 jul, 13:06 GMT-5") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_specific_long = ZonedDateTimeFormatter::create_specific_long(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_specific_long->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Specific Long: " << out;
    if (out != "11 jul, 13:06 hora de verano central") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_localized_offset_short = ZonedDateTimeFormatter::create_localized_offset_short(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_localized_offset_short->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Localized Offset Short: " << out;
    if (out != "11 jul, 13:06 GMT-5") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    std::unique_ptr<ZonedDateTimeFormatter> fmt_mdt_localized_offset_long = ZonedDateTimeFormatter::create_localized_offset_long(*locale.get(), *fmt_mdt).ok().value();
    out = fmt_mdt_localized_offset_long->format_iso(*date.get(), *time.get(), *time_zone_info.get()).ok().value();
    std::cout << "Fieldset MDT Localized Offset Long: " << out;
    if (out != "11 jul, 13:06 GMT-05:00") {
        std::cout << " (unexpected!)";
        saw_unexpected_output = true;
    }
    std::cout << std::endl;

    // Test *_to_parts and *_to_parts16 across Date, Time, DateTime, TimeZone, and Zoned formatters
    {
        std::unique_ptr<Parts> parts = Parts::create();

        // DateFormatter::format_iso_to_parts ("11 jul 2022")
        out = fmt_ymd->format_iso_to_parts(*date.get(), *parts);
        struct ExpectedPart {
            size_t start;
            size_t end;
            PartKind::Value kind;
            std::string_view text;
        };
        std::array<ExpectedPart, 5> expected_ymd = {{
            {0, 2, PartKind::DatetimeDay, "11"},
            {0, 2, PartKind::DecimalDigitsInteger, "11"},
            {3, 6, PartKind::DatetimeMonth, "jul"},
            {7, 11, PartKind::DatetimeYear, "2022"},
            {7, 11, PartKind::DecimalDigitsInteger, "2022"},
        }};
        if (out != "11 jul 2022" || parts->len() != expected_ymd.size()) {
            std::cout << "Unexpected DateFormatter format_iso_to_parts: " << out << " (len=" << parts->len() << ")" << std::endl;
            saw_unexpected_output = true;
        } else {
            for (size_t i = 0; i < expected_ymd.size(); ++i) {
                PartSpan span = (*parts)[i].value();
                std::string_view slice(out.data() + span.start, span.end - span.start);
                if (span.start != expected_ymd[i].start || span.end != expected_ymd[i].end ||
                    span.kind != expected_ymd[i].kind || slice != expected_ymd[i].text) {
                    std::cout << "DateFormatter part mismatch at " << i << ": (" << span.start << ".." << span.end << ", '" << slice << "')" << std::endl;
                    saw_unexpected_output = true;
                }
            }
        }

        // DateFormatter::format_same_calendar_to_parts & format_same_calendar_to_parts16
        auto sc_ok = fmt_ymd->format_same_calendar_to_parts(*date_greg.get(), *parts);
        if (!sc_ok.is_ok() || std::move(sc_ok).ok().value() != "11 jul 2022" || parts->len() != 5) {
            std::cout << "DateFormatter::format_same_calendar_to_parts failed on Gregorian" << std::endl;
            saw_unexpected_output = true;
        }
        auto sc_ok16 = fmt_ymd->format_same_calendar_to_parts16(*date_greg.get(), *parts);
        if (!sc_ok16.is_ok() || std::move(sc_ok16).ok().value() != u"11 jul 2022" || parts->len() != 5) {
            std::cout << "DateFormatter::format_same_calendar_to_parts16 failed on Gregorian" << std::endl;
            saw_unexpected_output = true;
        }
        if (fmt_ymd->format_same_calendar_to_parts(*date_coptic.get(), *parts).is_ok()) {
            std::cout << "DateFormatter::format_same_calendar_to_parts unexpectedly succeeded on Coptic" << std::endl;
            saw_unexpected_output = true;
        }

        // DateFormatterGregorian::format_iso_to_parts
        out = fmt_ymd_g->format_iso_to_parts(*date.get(), *parts);
        if (out != "11 de julio de 2022" || parts->len() != 5) {
            std::cout << "Unexpected DateFormatterGregorian format_iso_to_parts: " << out << std::endl;
            saw_unexpected_output = true;
        }

        // TimeFormatter::format_to_parts ("13:06")
        out = fmt_t->format_to_parts(*time.get(), *parts);
        if (out != "13:06" || parts->len() != 4 ||
            (*parts)[0].value().kind != PartKind::DatetimeHour ||
            (*parts)[2].value().kind != PartKind::DatetimeMinute) {
            std::cout << "Unexpected TimeFormatter format_to_parts: " << out << std::endl;
            saw_unexpected_output = true;
        }

        // DateTimeFormatter::format_iso_to_parts
        out = fmt_ymdt->format_iso_to_parts(*date.get(), *time.get(), *parts);
        if (out != "11 jul 2022, 13:06" || parts->len() != 9) {
            std::cout << "Unexpected DateTimeFormatter format_iso_to_parts: " << out << " (len=" << parts->len() << ")" << std::endl;
            saw_unexpected_output = true;
        }

        // TimeZoneFormatter::format_to_parts ("hora de Chicago")
        auto tz_res = fmt_generic_short->format_to_parts(*time_zone_info.get(), *parts);
        if (!tz_res.is_ok() || std::move(tz_res).ok().value() != "hora de Chicago" ||
            parts->len() != 1 || (*parts)[0].value().kind != PartKind::DatetimeTimeZoneName ||
            (*parts)[0].value().start != 0 || (*parts)[0].value().end != 15) {
            std::cout << "Unexpected TimeZoneFormatter format_to_parts" << std::endl;
            saw_unexpected_output = true;
        }

        // ZonedDateFormatter, ZonedTimeFormatter, ZonedDateTimeFormatter (*_to_parts and *_to_parts16)
        auto zd_res = fmt_md_generic_short->format_iso_to_parts(*date.get(), *time_zone_info.get(), *parts);
        if (!zd_res.is_ok() || std::move(zd_res).ok().value() != "11 jul hora de Chicago" ||
            parts->len() != 4 || (*parts)[3].value().kind != PartKind::DatetimeTimeZoneName) {
            std::cout << "Unexpected ZonedDateFormatter format_iso_to_parts" << std::endl;
            saw_unexpected_output = true;
        }
        auto zt_res = fmt_t_specific_short->format_to_parts(*time.get(), *time_zone_info.get(), *parts);
        if (!zt_res.is_ok() || std::move(zt_res).ok().value() != "13:06 GMT-5" ||
            parts->len() != 5 || (*parts)[4].value().kind != PartKind::DatetimeTimeZoneName) {
            std::cout << "Unexpected ZonedTimeFormatter format_to_parts" << std::endl;
            saw_unexpected_output = true;
        }
        auto zdt_res16 = fmt_mdt_generic_short->format_iso_to_parts16(*date.get(), *time.get(), *time_zone_info.get(), *parts);
        if (!zdt_res16.is_ok()) {
            std::cout << "ZonedDateTimeFormatter format_iso_to_parts16 failed" << std::endl;
            saw_unexpected_output = true;
        } else {
            std::u16string zdt16 = std::move(zdt_res16).ok().value();
            if (zdt16 != u"11 jul, 13:06 hora de Chicago" || parts->len() != 8) {
                std::cout << "Unexpected ZonedDateTimeFormatter format_iso_to_parts16 output" << std::endl;
                saw_unexpected_output = true;
            } else {
                PartSpan tz_span = (*parts)[7].value();
                std::u16string_view tz_slice(zdt16.data() + tz_span.start, tz_span.end - tz_span.start);
                if (tz_span.kind != PartKind::DatetimeTimeZoneName || tz_slice != u"hora de Chicago") {
                    std::cout << "Unexpected ZonedDateTimeFormatter timeZoneName span" << std::endl;
                    saw_unexpected_output = true;
                }
            }
        }
        auto zdt_sc = fmt_mdt_generic_short->format_same_calendar_to_parts(*date_greg.get(), *time.get(), *time_zone_info.get(), *parts);
        if (!zdt_sc.is_ok() || std::move(zdt_sc).ok().value() != "11 jul, 13:06 hora de Chicago" || parts->len() != 8) {
            std::cout << "Unexpected ZonedDateTimeFormatter format_same_calendar_to_parts" << std::endl;
            saw_unexpected_output = true;
        }
        if (fmt_mdt_generic_short->format_same_calendar_to_parts(*date_coptic.get(), *time.get(), *time_zone_info.get(), *parts).is_ok()) {
            std::cout << "ZonedDateTimeFormatter format_same_calendar_to_parts unexpectedly succeeded on Coptic" << std::endl;
            saw_unexpected_output = true;
        }
    }

    // DateTimeFieldNamesUnstable across all 12 ECMA-402 fields and styles
    {
        std::unique_ptr<Locale> en = Locale::from_string("en").ok().value();
        std::unique_ptr<Locale> fr = Locale::from_string("fr").ok().value();
        using FieldFn = std::optional<std::string> (*)(const Locale&);
        struct FieldExpectation {
            FieldFn long_fn;
            FieldFn short_fn;
            FieldFn narrow_fn;
            std::string_view long_name;
            std::string_view short_name;
            std::string_view narrow_name;
        };
        const std::array<FieldExpectation, 12> expected_en = {{
            {DateTimeFieldNamesUnstable::long_era, DateTimeFieldNamesUnstable::short_era, DateTimeFieldNamesUnstable::narrow_era, "era", "era", "era"},
            {DateTimeFieldNamesUnstable::long_year, DateTimeFieldNamesUnstable::short_year, DateTimeFieldNamesUnstable::narrow_year, "year", "yr.", "yr"},
            {DateTimeFieldNamesUnstable::long_quarter, DateTimeFieldNamesUnstable::short_quarter, DateTimeFieldNamesUnstable::narrow_quarter, "quarter", "qtr.", "qtr"},
            {DateTimeFieldNamesUnstable::long_month, DateTimeFieldNamesUnstable::short_month, DateTimeFieldNamesUnstable::narrow_month, "month", "mo.", "mo"},
            {DateTimeFieldNamesUnstable::long_week_of_year, DateTimeFieldNamesUnstable::short_week_of_year, DateTimeFieldNamesUnstable::narrow_week_of_year, "week", "wk.", "wk"},
            {DateTimeFieldNamesUnstable::long_weekday, DateTimeFieldNamesUnstable::short_weekday, DateTimeFieldNamesUnstable::narrow_weekday, "day of the week", "day of wk.", "day of wk."},
            {DateTimeFieldNamesUnstable::long_day, DateTimeFieldNamesUnstable::short_day, DateTimeFieldNamesUnstable::narrow_day, "day", "day", "day"},
            {DateTimeFieldNamesUnstable::long_day_period, DateTimeFieldNamesUnstable::short_day_period, DateTimeFieldNamesUnstable::narrow_day_period, "AM/PM", "AM/PM", "AM/PM"},
            {DateTimeFieldNamesUnstable::long_hour, DateTimeFieldNamesUnstable::short_hour, DateTimeFieldNamesUnstable::narrow_hour, "hour", "hr.", "hr"},
            {DateTimeFieldNamesUnstable::long_minute, DateTimeFieldNamesUnstable::short_minute, DateTimeFieldNamesUnstable::narrow_minute, "minute", "min.", "min"},
            {DateTimeFieldNamesUnstable::long_second, DateTimeFieldNamesUnstable::short_second, DateTimeFieldNamesUnstable::narrow_second, "second", "sec.", "sec"},
            {DateTimeFieldNamesUnstable::long_time_zone_name, DateTimeFieldNamesUnstable::short_time_zone_name, DateTimeFieldNamesUnstable::narrow_time_zone_name, "time zone", "zone", "zone"},
        }};
        for (const auto& entry : expected_en) {
            auto l = entry.long_fn(*en);
            auto s = entry.short_fn(*en);
            auto n = entry.narrow_fn(*en);
            if (!l.has_value() || std::move(l).value() != entry.long_name ||
                !s.has_value() || std::move(s).value() != entry.short_name ||
                !n.has_value() || std::move(n).value() != entry.narrow_name) {
                std::cout << "Unexpected DateTimeFieldNamesUnstable output for en" << std::endl;
                saw_unexpected_output = true;
            }
        }
        auto fr_long = DateTimeFieldNamesUnstable::long_year(*fr);
        auto fr_short = DateTimeFieldNamesUnstable::short_year(*fr);
        auto fr_narrow = DateTimeFieldNamesUnstable::narrow_year(*fr);
        if (!fr_long.has_value() || std::move(fr_long).value() != "année" ||
            !fr_short.has_value() || std::move(fr_short).value() != "an" ||
            !fr_narrow.has_value() || std::move(fr_narrow).value() != "a") {
            std::cout << "Unexpected DateTimeFieldNamesUnstable output for fr" << std::endl;
            saw_unexpected_output = true;
        }

        for (const char* missing_loc : {"und", "tlh"}) {
            std::unique_ptr<Locale> loc = Locale::from_string(missing_loc).ok().value();
            for (FieldFn fn : {
                     DateTimeFieldNamesUnstable::long_day_period,
                     DateTimeFieldNamesUnstable::short_day_period,
                     DateTimeFieldNamesUnstable::narrow_day_period,
                     DateTimeFieldNamesUnstable::long_time_zone_name,
                     DateTimeFieldNamesUnstable::short_time_zone_name,
                     DateTimeFieldNamesUnstable::narrow_time_zone_name,
                 }) {
                if (fn(*loc).has_value()) {
                    std::cout << "DateTimeFieldNamesUnstable unexpectedly succeeded for " << missing_loc << std::endl;
                    saw_unexpected_output = true;
                }
            }
        }
    }

    if (saw_unexpected_output) {
        return 1;
    }

    return 0;
}
