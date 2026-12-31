// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#include <icu4x/DataError.hpp>
#include <icu4x/Locale.hpp>
#include <icu4x/LocaleNamesUnstable.hpp>
#include <icu4x/Logger.hpp>

#include <iostream>

using namespace icu4x;

static bool test_locale(Locale &locale, std::string_view expectedString,
                        const char *message) {
  std::string actualString = locale.to_string();
  std::cout << message << ": \"" << actualString << "\"" << std::endl;
  if (actualString != expectedString) {
    std::cout << "Locale did not match expected: \"" << expectedString << "\""
              << std::endl;
    return false;
  }
  return true;
}

static bool test_string(std::string_view actualString,
                        std::string_view expectedString, const char *message) {
  std::cout << message << ": \"" << actualString << "\"" << std::endl;
  if (actualString != expectedString) {
    std::cout << "String did not match expected: \"" << expectedString << "\""
              << std::endl;
    return false;
  }
  return true;
}

int main() {
  Logger::init_simple_logger();
  std::unique_ptr<Locale> locale = Locale::from_string("es-ES").ok().value();
  if (!test_locale(*locale.get(), "es-ES", "Created a locale")) {
    return 1;
  }

  locale->set_language("en").ok();
  if (!test_locale(*locale.get(), "en-ES", "The language can be updated")) {
    return 1;
  }

  locale->set_region("US").ok();
  if (!test_locale(*locale.get(), "en-US", "The region can be updated")) {
    return 1;
  }

  locale->set_script("Latn").ok();
  if (!test_locale(*locale.get(), "en-Latn-US", "The script can be updated")) {
    return 1;
  }

  if (!test_string(locale->language(), "en",
                   "The language can be accessed")) {
    return 1;
  }
  if (!test_string(locale->region().value(), "US",
                   "The region can be accessed")) {
    return 1;
  }
  if (!test_string(locale->script().value(), "Latn",
                   "The script can be accessed")) {
    return 1;
  }

  locale->set_language("").ok();
  if (!test_locale(*locale.get(), "und-Latn-US", "Removed the language")) {
    return 1;
  }

  locale->set_region("").ok();
  if (locale->region().has_value()) {
    std::cout << "Expected region to be an err" << std::endl;
    return 1;
  }
  if (!test_locale(*locale.get(), "und-Latn", "Removed the region")) {
    return 1;
  }

  locale->set_script("").ok();
  if (locale->script().has_value()) {
    std::cout << "Expected script to be an err" << std::endl;
    return 1;
  }
  if (!test_locale(*locale.get(), "und", "Removed the script")) {
    return 1;
  }

  locale = Locale::from_string("en-US-u-hc-h12").ok().value();
  if (!test_string(locale->get_unicode_extension("hc").value(), "h12",
                   "The unicode extension can be accessed")) {
    return 1;
  }
  if (!test_string(locale->basename(), "en-US",
                   "The basename can be accessed")) {
    return 1;
  }

  locale = Locale::unknown();
  if (!test_locale(*locale.get(), "und", "Created an undefined locale")) {
    return 1;
  }

  // --- Variant Tests ---
  locale = Locale::from_string("en-US-valencia").ok().value();
  if (locale->variant_count() != 1) {
    std::cout << "Expected 1 variant, got " << locale->variant_count() << std::endl;
    return 1;
  }
  if (!locale->has_variant("valencia")) {
    std::cout << "Expected locale to have 'valencia' variant" << std::endl;
    return 1;
  }

  // Add a variant (returns Result<bool, Error>)
  auto added = locale->add_variant("posix").ok().value();
  if (!added) {
    std::cout << "Expected add_variant to return true for new variant" << std::endl;
    return 1;
  }
  if (locale->variant_count() != 2) {
    std::cout << "After add, expected 2 variants, got " << locale->variant_count() << std::endl;
    return 1;
  }

  // Add duplicate (should return false)
  auto addedDup = locale->add_variant("posix").ok().value();
  if (addedDup) {
    std::cout << "Expected add_variant to return false for duplicate" << std::endl;
    return 1;
  }

  // Remove a variant (returns bool)
  auto removed = locale->remove_variant("posix");
  if (!removed) {
    std::cout << "Expected remove_variant to return true" << std::endl;
    return 1;
  }
  if (locale->variant_count() != 1) {
    std::cout << "After remove, expected 1 variant" << std::endl;
    return 1;
  }

  // Remove non-existent (returns false)
  auto removedNone = locale->remove_variant("posix");
  if (removedNone) {
    std::cout << "Expected remove_variant to return false for non-existent" << std::endl;
    return 1;
  }

  // Clear variants
  locale->clear_variants();
  if (locale->variant_count() != 0) {
    std::cout << "After clear, expected 0 variants" << std::endl;
    return 1;
  }
  std::cout << "Variant tests passed!" << std::endl;

  // Display names
  std::string out;
  std::cout << "Fetching display names..." << std::endl;

  // Region display name
  std::unique_ptr<Locale> formattingLocale = Locale::from_string("fr").ok().value();
  auto regionRes = LocaleNamesUnstable::for_region_light(*formattingLocale.get(), "GB");
  if (!regionRes.has_value()) {
    std::cout << "Expected region display name for GB" << std::endl;
    return 1;
  }
  out = std::move(regionRes).value();
  std::cout << "formatting locale 'fr', region 'GB': " << out << std::endl;
  if (!test_string(out, "Royaume-Uni", "Region display name in French")) {
    return 1;
  }
  if (LocaleNamesUnstable::for_region_light(*formattingLocale.get(), "XQ").has_value() ||
      LocaleNamesUnstable::for_region_light(*formattingLocale.get(), "INVALID").has_value()) {
    std::cout << "Expected empty result for unknown/invalid region" << std::endl;
    return 1;
  }

  // Script display name
  auto scriptRes = LocaleNamesUnstable::for_script_light(*formattingLocale.get(), "Latn");
  if (!scriptRes.has_value()) {
    std::cout << "Expected script display name for Latn" << std::endl;
    return 1;
  }
  out = std::move(scriptRes).value();
  std::cout << "formatting locale 'fr', script 'Latn': " << out << std::endl;
  if (!test_string(out, "latin", "Script display name in French")) {
    return 1;
  }
  if (LocaleNamesUnstable::for_script_light(*formattingLocale.get(), "Qaaa").has_value() ||
      LocaleNamesUnstable::for_script_light(*formattingLocale.get(), "INVALID").has_value()) {
    std::cout << "Expected empty result for unknown/invalid script" << std::endl;
    return 1;
  }

  // Variant display name
  auto variantRes = LocaleNamesUnstable::for_variant_heavy(*formattingLocale.get(), "fonipa");
  if (!variantRes.has_value()) {
    std::cout << "Expected variant display name for fonipa" << std::endl;
    return 1;
  }
  out = std::move(variantRes).value();
  std::cout << "formatting locale 'fr', variant 'fonipa': " << out << std::endl;
  if (!test_string(out, "alphabet phonétique international", "Variant display name in French")) {
    return 1;
  }
  if (LocaleNamesUnstable::for_variant_heavy(*formattingLocale.get(), "zzzzz").has_value() ||
      LocaleNamesUnstable::for_variant_heavy(*formattingLocale.get(), "bad!").has_value()) {
    std::cout << "Expected empty result for unknown/invalid variant" << std::endl;
    return 1;
  }

  // Language identifier display name
  std::unique_ptr<Locale> targetLocale = Locale::from_string("en-US").ok().value();
  out = LocaleNamesUnstable::for_language_identifier_light(*formattingLocale.get(), *targetLocale.get(), LanguageDisplayUnstable::Dialect).ok().value();
  std::cout << "formatting locale 'fr', langid 'en-US': " << out << std::endl;
  if (!test_string(out, "anglais américain", "Language identifier display name in French")) {
    return 1;
  }

  std::unique_ptr<Locale> enLocale = Locale::from_string("en").ok().value();
  std::unique_ptr<Locale> partialLang = Locale::from_string("it-Qabc-150").ok().value();
  auto partialNoFallback = LocaleNamesUnstable::for_language_identifier_light(*enLocale.get(), *partialLang.get(), LanguageDisplayUnstable::Dialect);
  if (partialNoFallback.is_ok() ||
      std::move(partialNoFallback).err().value() != DataError::IdentifierNotFound) {
    std::cout << "Expected IdentifierNotFound for it-Qabc-150 without fallback" << std::endl;
    return 1;
  }
  std::string partialWithFallback = LocaleNamesUnstable::for_language_identifier_light_with_fallback(*enLocale.get(), *partialLang.get(), LanguageDisplayUnstable::Dialect).ok().value();
  if (!test_string(partialWithFallback, "Italian (Qabc, Europe)", "Partial language identifier with fallback")) {
    return 1;
  }

  std::unique_ptr<Locale> unknownLang = Locale::from_string("tlh").ok().value();
  auto unknownNoFallback = LocaleNamesUnstable::for_language_identifier_light(*enLocale.get(), *unknownLang.get(), LanguageDisplayUnstable::Dialect);
  if (unknownNoFallback.is_ok() ||
      std::move(unknownNoFallback).err().value() != DataError::IdentifierNotFound) {
    std::cout << "Expected IdentifierNotFound for tlh without fallback" << std::endl;
    return 1;
  }
  std::string unknownWithFallback = LocaleNamesUnstable::for_language_identifier_light_with_fallback(*enLocale.get(), *unknownLang.get(), LanguageDisplayUnstable::Dialect).ok().value();
  if (!test_string(unknownWithFallback, "tlh", "Unknown language identifier with fallback")) {
    return 1;
  }

  return 0;
}
