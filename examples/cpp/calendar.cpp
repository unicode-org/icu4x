// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/CalendarNamesUnstable.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/Logger.hpp>

#include <iostream>
#include <memory>
#include <string>

using namespace icu4x;

int main() {
    Logger::init_simple_logger();

    std::unique_ptr<Locale> en = Locale::from_string("en").ok().value();
    std::unique_ptr<Locale> fr_ca = Locale::from_string("fr-CA").ok().value();
    std::unique_ptr<Locale> und = Locale::from_string("und").ok().value();

    auto greg = CalendarNamesUnstable::for_calendar(*en, "gregory");
    if (!greg.has_value() || greg.value() != "Gregorian Calendar") {
        std::cout << "Unexpected CalendarNamesUnstable output for en/gregory" << std::endl;
        return 1;
    }
    std::cout << "Calendar display name (en, gregory): " << greg.value() << std::endl;

    auto iso = CalendarNamesUnstable::for_calendar(*en, "iso8601");
    if (!iso.has_value() || iso.value() != "Gregorian Calendar (ISO 8601 Weeks)") {
        std::cout << "Unexpected CalendarNamesUnstable output for en/iso8601" << std::endl;
        return 1;
    }

    auto umalqura = CalendarNamesUnstable::for_calendar(*en, "islamic-umalqura");
    if (!umalqura.has_value() || umalqura.value() != "Hijri Calendar (Umm al-Qura)") {
        std::cout << "Unexpected CalendarNamesUnstable output for en/islamic-umalqura" << std::endl;
        return 1;
    }

    auto islamic = CalendarNamesUnstable::for_calendar(*en, "islamic");
    auto islamic_rgsa = CalendarNamesUnstable::for_calendar(*en, "islamic-rgsa");
    if (!islamic.has_value() || !islamic_rgsa.has_value()) {
        std::cout << "Expected CalendarNamesUnstable values for islamic and islamic-rgsa" << std::endl;
        return 1;
    }

    auto ethioaa = CalendarNamesUnstable::for_calendar(*en, "ethioaa");
    auto ethiopic_amete_alem = CalendarNamesUnstable::for_calendar(*en, "ethiopic-amete-alem");
    if (!ethioaa.has_value() || !ethiopic_amete_alem.has_value() ||
        ethioaa.value() != ethiopic_amete_alem.value()) {
        std::cout << "Expected equal CalendarNamesUnstable values for ethioaa and ethiopic-amete-alem" << std::endl;
        return 1;
    }

    auto fr_greg = CalendarNamesUnstable::for_calendar(*fr_ca, "gregory");
    if (!fr_greg.has_value() || fr_greg.value() != "calendrier grégorien") {
        std::cout << "Unexpected CalendarNamesUnstable output for fr-CA/gregory" << std::endl;
        return 1;
    }
    std::cout << "Calendar display name (fr-CA, gregory): " << fr_greg.value() << std::endl;

    if (CalendarNamesUnstable::for_calendar(*und, "gregory").has_value()) {
        std::cout << "CalendarNamesUnstable unexpectedly succeeded for und/gregory" << std::endl;
        return 1;
    }

    if (CalendarNamesUnstable::for_calendar(*en, "unknown").has_value() ||
        CalendarNamesUnstable::for_calendar(*en, "not a calendar!").has_value()) {
        std::cout << "CalendarNamesUnstable unexpectedly succeeded for unknown/invalid calendar" << std::endl;
        return 1;
    }

    return 0;
}
