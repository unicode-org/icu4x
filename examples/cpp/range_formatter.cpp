// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/DateAddOptions.hpp>
#include <icu4x/DateDuration.hpp>
#include <icu4x/DateRangeFormatter.hpp>
#include <icu4x/DateRangeFormatterGregorian.hpp>
#include <icu4x/DateTimeRangeFormatter.hpp>
#include <icu4x/DateTimeRangeFormatterGregorian.hpp>
#include <icu4x/TimeRangeFormatter.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>

#include <array>
#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> locale = Locale::from_string("en").ok().value();
    std::cout << "Running range formatter C++ test for locale " << locale->to_string() << std::endl;

    bool saw_unexpected_output = false;

    // Dates for range testing
    std::unique_ptr<IsoDate> start_date = IsoDate::create(2023, 12, 22).ok().value();
    DateDuration one_day = DateDuration::for_days(1);
    DateAddOptions add_options = { /* .overflow = */ std::nullopt };
    std::unique_ptr<IsoDate> end_next_day = start_date->try_add_with_options(one_day, add_options).ok().value();

    // Times for range testing
    std::unique_ptr<Time> start_time = Time::create(9, 0, 0, 0).ok().value();
    std::unique_ptr<Time> end_time = Time::create(17, 0, 0, 0).ok().value();

    std::string out;

    // 1. DateRangeFormatter (YMD medium)
    {
        std::unique_ptr<DateRangeFormatter> fmt = DateRangeFormatter::create_ymd(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        out = fmt->format_iso(*start_date.get(), *end_next_day.get());
        std::cout << "DateRangeFormatter YMD: " << out;
        if (out != "Dec 22 – 23, 2023") {
            std::cout << " (unexpected!)";
            saw_unexpected_output = true;
        }
        std::cout << std::endl;
    }

    // 2. DateRangeFormatterGregorian (YMD medium)
    {
        std::unique_ptr<DateRangeFormatterGregorian> fmt = DateRangeFormatterGregorian::create_ymd(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        out = fmt->format_iso(*start_date.get(), *end_next_day.get());
        std::cout << "DateRangeFormatterGregorian YMD: " << out;
        if (out != "Dec 22 – 23, 2023") {
            std::cout << " (unexpected!)";
            saw_unexpected_output = true;
        }
        std::cout << std::endl;
    }

    // 3. TimeRangeFormatter (T medium)
    {
        std::unique_ptr<TimeRangeFormatter> fmt = TimeRangeFormatter::create(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        out = fmt->format(*start_time.get(), *end_time.get());
        std::cout << "TimeRangeFormatter: " << out;
        if (out != "9:00 AM – 5:00 PM") {
            std::cout << " (unexpected!)";
            saw_unexpected_output = true;
        }
        std::cout << std::endl;
    }

    // 4. DateTimeRangeFormatter (YMDT medium)
    {
        std::unique_ptr<DateTimeRangeFormatter> fmt = DateTimeRangeFormatter::create_ymdt(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt, std::nullopt).ok().value();
        out = fmt->format_iso(*start_date.get(), *start_time.get(), *end_next_day.get(), *end_time.get());
        std::cout << "DateTimeRangeFormatter YMDT: " << out;
        if (out != "Dec 22, 2023, 9:00:00 AM – Dec 23, 2023, 5:00:00 PM") {
            std::cout << " (unexpected!)";
            saw_unexpected_output = true;
        }
        std::cout << std::endl;
    }

    // 5. *_to_parts and *_to_parts16 (U+2009 THIN SPACE and U+2013 EN DASH: 3 UTF-8 bytes vs 1 UTF-16 code unit each)
    {
        std::unique_ptr<Parts> parts = Parts::create();

        std::unique_ptr<DateRangeFormatter> fmt = DateRangeFormatter::create_ymd(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        out = fmt->format_iso_to_parts(*start_date.get(), *end_next_day.get(), *parts);
        struct ExpectedPart8 {
            size_t start;
            size_t end;
            PartKind::Value kind;
            std::string_view text;
        };
        // "Dec 22" = [0..6), "\u2009–\u2009" = [6..15), "23, 2023" = [15..23)
        std::array<ExpectedPart8, 9> expected8 = {{
            {0, 15, PartKind::DatetimeRangeStart, "Dec 22\u2009–\u2009"},
            {0, 3, PartKind::DatetimeMonth, "Dec"},
            {4, 6, PartKind::DatetimeDay, "22"},
            {4, 6, PartKind::DecimalDigitsInteger, "22"},
            {15, 23, PartKind::DatetimeRangeEnd, "23, 2023"},
            {15, 17, PartKind::DatetimeDay, "23"},
            {15, 17, PartKind::DecimalDigitsInteger, "23"},
            {19, 23, PartKind::DatetimeYear, "2023"},
            {19, 23, PartKind::DecimalDigitsInteger, "2023"},
        }};
        if (out != "Dec 22\u2009–\u200923, 2023" || parts->len() != expected8.size()) {
            std::cout << "Unexpected DateRangeFormatter format_iso_to_parts: " << out << " (len=" << parts->len() << ")" << std::endl;
            saw_unexpected_output = true;
        } else {
            for (size_t i = 0; i < expected8.size(); ++i) {
                PartSpan span = (*parts)[i].value();
                std::string_view slice(out.data() + span.start, span.end - span.start);
                if (span.start != expected8[i].start || span.end != expected8[i].end ||
                    span.kind != expected8[i].kind || slice != expected8[i].text) {
                    std::cout << "UTF-8 range part mismatch at " << i << ": (" << span.start << ".." << span.end << ", '" << slice << "')" << std::endl;
                    saw_unexpected_output = true;
                }
            }
        }

        // UTF-16 offsets: "Dec 22\u2009\u2013\u2009" = [0..9), "23, 2023" = [9..17)
        std::u16string out16 = fmt->format_iso_to_parts16(*start_date.get(), *end_next_day.get(), *parts);
        if (out16 != u"Dec 22\u2009\u2013\u200923, 2023" || parts->len() != 9 ||
            (*parts)[0].value().kind != PartKind::DatetimeRangeStart ||
            (*parts)[0].value().kind.category() != PartCategory::DatetimeRange ||
            (*parts)[0].value().start != 0 || (*parts)[0].value().end != 9 ||
            (*parts)[4].value().kind != PartKind::DatetimeRangeEnd ||
            (*parts)[4].value().start != 9 || (*parts)[4].value().end != 17) {
            std::cout << "Unexpected DateRangeFormatter format_iso_to_parts16 spans" << std::endl;
            saw_unexpected_output = true;
        }

        // DateRangeFormatterGregorian, TimeRangeFormatter, DateTimeRangeFormatter
        std::unique_ptr<DateRangeFormatterGregorian> gfmt = DateRangeFormatterGregorian::create_ymd(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        if (gfmt->format_iso_to_parts(*start_date.get(), *end_next_day.get(), *parts) != "Dec 22\u2009–\u200923, 2023" || parts->len() != 9) {
            std::cout << "Unexpected DateRangeFormatterGregorian format_iso_to_parts" << std::endl;
            saw_unexpected_output = true;
        }

        std::unique_ptr<TimeRangeFormatter> tfmt = TimeRangeFormatter::create(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt).ok().value();
        std::string tout = tfmt->format_to_parts(*start_time.get(), *end_time.get(), *parts);
        if (tout != "9:00\u202fAM\u2009–\u20095:00\u202fPM" || parts->len() == 0 ||
            (*parts)[0].value().kind != PartKind::DatetimeRangeStart) {
            std::cout << "Unexpected TimeRangeFormatter format_to_parts: " << tout << std::endl;
            saw_unexpected_output = true;
        }

        std::unique_ptr<DateTimeRangeFormatter> dtfmt = DateTimeRangeFormatter::create_ymdt(*locale.get(), DateTimeLength::Medium, std::nullopt, std::nullopt, std::nullopt).ok().value();
        std::string dtout = dtfmt->format_iso_to_parts(*start_date.get(), *start_time.get(), *end_next_day.get(), *end_time.get(), *parts);
        if (dtout != "Dec 22, 2023, 9:00:00\u202fAM\u2009–\u2009Dec 23, 2023, 5:00:00\u202fPM" || parts->len() == 0 ||
            (*parts)[0].value().kind != PartKind::DatetimeRangeStart) {
            std::cout << "Unexpected DateTimeRangeFormatter format_iso_to_parts: " << dtout << std::endl;
            saw_unexpected_output = true;
        }
    }

    if (saw_unexpected_output) {
        return 1;
    }
    return 0;
}
