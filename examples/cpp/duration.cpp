// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/Duration.hpp>
#include <icu4x/DurationBaseStyle.hpp>
#include <icu4x/DurationFieldDisplay.hpp>
#include <icu4x/DurationFormatter.hpp>
#include <icu4x/DurationFormatterError.hpp>
#include <icu4x/DurationFormatterOptionsV1.hpp>
#include <icu4x/DurationSign.hpp>
#include <icu4x/DurationUnitStyle.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>
#include <icu4x/PartCategory.hpp>
#include <icu4x/PartKind.hpp>
#include <icu4x/PartSpan.hpp>
#include <icu4x/Parts.hpp>

#include <array>
#include <iostream>
#include <memory>
#include <string>
#include <string_view>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();
    std::unique_ptr<Locale> locale = Locale::from_string("en").ok().value();

    // 1. Default Short style
    {
        DurationFormatterOptionsV1 options = DurationFormatterOptionsV1();
        options.base = DurationBaseStyle::Short;
        std::unique_ptr<DurationFormatter> formatter =
            DurationFormatter::create_v1(*locale.get(), options).ok().value();

        Duration duration = {
            /* .sign = */ DurationSign::Positive,
            /* .years = */ 1,
            /* .months = */ 2,
            /* .weeks = */ 3,
            /* .days = */ 4,
            /* .hours = */ 5,
            /* .minutes = */ 6,
            /* .seconds = */ 7,
            /* .milliseconds = */ 0,
            /* .microseconds = */ 0,
            /* .nanoseconds = */ 0,
        };

        std::string out = formatter->format(duration);
        std::cout << "Formatted duration (short): " << out << std::endl;
        if (out != "1 yr, 2 mths, 3 wks, 4 days, 5 hr, 6 min, 7 sec") {
            std::cout << "Output does not match expected output" << std::endl;
            return 1;
        }
    }

    // 2. Digital style with negative sign, always-visible years, and fractional subseconds
    {
        DurationFormatterOptionsV1 options = DurationFormatterOptionsV1();
        options.base = DurationBaseStyle::Digital;
        options.year_visibility = DurationFieldDisplay::Always;

        std::unique_ptr<DurationFormatter> formatter =
            DurationFormatter::create_v1(*locale.get(), options).ok().value();

        Duration duration = {
            /* .sign = */ DurationSign::Negative,
            /* .years = */ 0,
            /* .months = */ 2,
            /* .weeks = */ 3,
            /* .days = */ 0,
            /* .hours = */ 12,
            /* .minutes = */ 1,
            /* .seconds = */ 5,
            /* .milliseconds = */ 130,
            /* .microseconds = */ 140,
            /* .nanoseconds = */ 0,
        };

        std::string out = formatter->format(duration);
        std::cout << "Formatted duration (digital): " << out << std::endl;
        if (out != "-0 yrs, 2 mths, 3 wks, 12:01:05.13014") {
            std::cout << "Output does not match expected output" << std::endl;
            return 1;
        }
    }

    // 3. Invalid options validation
    {
        DurationFormatterOptionsV1 options = DurationFormatterOptionsV1();
        options.base = DurationBaseStyle::Short;
        options.fractional_digits = 10;
        auto res = DurationFormatter::create_v1(*locale.get(), options);
        if (res.is_ok() || std::move(res).err().value() != DurationFormatterError::FractionalDigitsOutOfRange) {
            std::cout << "Expected FractionalDigitsOutOfRange error" << std::endl;
            return 1;
        }
    }

    // 4. format_to_parts (Short style with nested list/duration/decimal parts) and format_to_parts16 (Digital style)
    {
        DurationFormatterOptionsV1 options = DurationFormatterOptionsV1();
        options.base = DurationBaseStyle::Short;
        std::unique_ptr<DurationFormatter> formatter =
            DurationFormatter::create_v1(*locale.get(), options).ok().value();

        Duration duration = {
            /* .sign = */ DurationSign::Positive,
            /* .years = */ 1,
            /* .months = */ 2,
            /* .weeks = */ 0,
            /* .days = */ 0,
            /* .hours = */ 0,
            /* .minutes = */ 0,
            /* .seconds = */ 0,
            /* .milliseconds = */ 0,
            /* .microseconds = */ 0,
            /* .nanoseconds = */ 0,
        };

        std::unique_ptr<Parts> parts = Parts::create();
        std::string out = formatter->format_to_parts(duration, *parts);
        if (out != "1 yr, 2 mths") {
            std::cout << "Unexpected Duration format_to_parts output: " << out << std::endl;
            return 1;
        }

        struct ExpectedPart {
            size_t start;
            size_t end;
            PartKind::Value kind;
            std::string_view text;
        };
        std::array<ExpectedPart, 7> expected = {{
            {0, 4, PartKind::ListElement, "1 yr"},
            {0, 4, PartKind::DurationYear, "1 yr"},
            {0, 1, PartKind::DecimalDigitsInteger, "1"},
            {4, 6, PartKind::ListLiteral, ", "},
            {6, 12, PartKind::ListElement, "2 mths"},
            {6, 12, PartKind::DurationMonth, "2 mths"},
            {6, 7, PartKind::DecimalDigitsInteger, "2"},
        }};
        if (parts->len() != expected.size()) {
            std::cout << "Expected " << expected.size() << " duration parts, got " << parts->len() << std::endl;
            return 1;
        }
        for (size_t i = 0; i < expected.size(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::string_view slice(out.data() + span.start, span.end - span.start);
            if (span.start != expected[i].start || span.end != expected[i].end ||
                span.kind != expected[i].kind || slice != expected[i].text) {
                std::cout << "Duration part mismatch at " << i << ": (" << span.start << ".." << span.end << ", '" << slice << "')" << std::endl;
                return 1;
            }
        }

        DurationFormatterOptionsV1 digital_options = DurationFormatterOptionsV1();
        digital_options.base = DurationBaseStyle::Digital;
        std::unique_ptr<DurationFormatter> digital_fmt =
            DurationFormatter::create_v1(*locale.get(), digital_options).ok().value();
        Duration digital_dur = {
            /* .sign = */ DurationSign::Positive,
            /* .years = */ 0,
            /* .months = */ 0,
            /* .weeks = */ 0,
            /* .days = */ 0,
            /* .hours = */ 12,
            /* .minutes = */ 1,
            /* .seconds = */ 5,
            /* .milliseconds = */ 130,
            /* .microseconds = */ 0,
            /* .nanoseconds = */ 0,
        };
        std::u16string out16 = digital_fmt->format_to_parts16(digital_dur, *parts);
        if (out16 != u"12:01:05.13") {
            std::cout << "Unexpected Digital Duration format_to_parts16 output" << std::endl;
            return 1;
        }
        bool saw_duration_literal = false;
        bool saw_duration_second = false;
        bool saw_fraction = false;
        for (size_t i = 0; i < parts->len(); ++i) {
            PartSpan span = (*parts)[i].value();
            std::u16string_view slice(out16.data() + span.start, span.end - span.start);
            if (span.kind == PartKind::DurationLiteral && slice == u":") {
                saw_duration_literal = true;
            } else if (span.kind == PartKind::DurationSecond && slice == u"05.13") {
                saw_duration_second = true;
            } else if (span.kind == PartKind::DecimalDigitsFraction && slice == u"13") {
                saw_fraction = true;
            }
        }
        if (!saw_duration_literal || !saw_duration_second || !saw_fraction) {
            std::cout << "Missing expected digital duration parts" << std::endl;
            return 1;
        }
    }

    return 0;
}
