use crate::display::CandidateDisplay;
use crate::identity::merge_groups;
use crate::{WindowsDisplay, WindowsError, dxva2, sdk};

/// Enumerates displays without emitting recoverable diagnostics.
pub fn enumerate() -> Result<Vec<WindowsDisplay>, WindowsError> {
    enumerate_with_diagnostics(|_| {})
}

/// Enumerates displays and reports recoverable diagnostics to the caller.
pub fn enumerate_with_diagnostics(
    mut diagnostic: impl FnMut(String),
) -> Result<Vec<WindowsDisplay>, WindowsError> {
    let standard = (
        "dxva2",
        dxva2::enumerate().map(|standard| {
            standard
                .into_iter()
                .map(CandidateDisplay::from_standard)
                .collect::<Vec<_>>()
        }),
    );
    let raw = sdk::enumerate_providers(&mut diagnostic).map(|(provider, result)| {
        (
            provider,
            result.map(|displays| {
                displays
                    .into_iter()
                    .map(CandidateDisplay::from_raw)
                    .collect::<Vec<_>>()
            }),
        )
    });

    let candidates =
        collect_provider_results(std::iter::once(standard).chain(raw), &mut diagnostic)?;

    // Plan against ALL original outputs, never against an incrementally merged list.
    let identities: Vec<_> = candidates.iter().map(CandidateDisplay::identity).collect();
    let groups = merge_groups(&identities, &mut diagnostic);
    let mut merged: Vec<CandidateDisplay> = Vec::new();
    let mut destinations: Vec<Option<usize>> = vec![None; candidates.len()];
    for (index, candidate) in candidates.into_iter().enumerate() {
        let group = groups[index];
        if let Some(destination) = destinations[group] {
            merged[destination].merge(candidate);
        } else {
            destinations[group] = Some(merged.len());
            merged.push(candidate);
        }
    }
    Ok(merged
        .into_iter()
        .map(CandidateDisplay::into_display)
        .collect())
}

fn collect_provider_results<T>(
    results: impl IntoIterator<Item = (&'static str, Result<Vec<T>, WindowsError>)>,
    diagnostic: &mut dyn FnMut(String),
) -> Result<Vec<T>, WindowsError> {
    let mut displays = Vec::new();
    let mut any_provider_succeeded = false;
    let mut deferred_library_diagnostics = Vec::new();
    let mut first_error = None;
    let mut first_library_error = None;

    for (provider, result) in results {
        match result {
            Ok(found) => {
                any_provider_succeeded = true;
                displays.extend(found);
            }
            Err(error @ WindowsError::Library { .. }) => {
                // Missing optional vendor DLLs are expected on machines without that GPU vendor.
                deferred_library_diagnostics
                    .push(format!("{provider} enumeration failed: {error}"));
                if first_library_error.is_none() {
                    first_library_error = Some(error);
                }
            }
            Err(error) => {
                diagnostic(format!("{provider} enumeration failed: {error}"));
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }

    if displays.is_empty() {
        if !any_provider_succeeded {
            for warning in deferred_library_diagnostics {
                diagnostic(warning);
            }
            if let Some(error) = first_error.or(first_library_error) {
                return Err(error);
            }
        } else if let Some(error) = first_error {
            return Err(error);
        }
    }

    Ok(displays)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    fn missing_library(provider: &'static str) -> WindowsError {
        WindowsError::Library {
            provider,
            source: io::Error::from(io::ErrorKind::NotFound),
        }
    }

    fn call_error(provider: &'static str) -> WindowsError {
        WindowsError::Call {
            provider,
            operation: "enumerate",
            code: -1,
        }
    }

    #[test]
    fn zero_displays_with_missing_other_vendor_libraries_returns_empty_ok() {
        let mut diagnostics = Vec::new();
        let result: Result<Vec<u32>, _> = collect_provider_results(
            [
                ("dxva2", Ok(Vec::new())),
                ("IGCL", Err(missing_library("Intel IGCL"))),
                ("ADL", Err(missing_library("AMD ADL"))),
                ("NvAPI", Ok(Vec::new())),
            ],
            &mut |warning| diagnostics.push(warning),
        );
        assert_eq!(result.unwrap(), Vec::<u32>::new());
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn real_provider_error_is_reported_even_when_another_provider_succeeds() {
        let mut diagnostics = Vec::new();
        let result = collect_provider_results(
            [
                ("dxva2", Ok(vec![1_u32])),
                ("IGCL", Err(missing_library("Intel IGCL"))),
                ("ADL", Err(call_error("AMD ADL"))),
            ],
            &mut |warning| diagnostics.push(warning),
        );
        assert_eq!(result.unwrap(), vec![1]);
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].contains("ADL enumeration failed"));
    }

    #[test]
    fn all_providers_failing_reports_diagnostics_and_returns_error() {
        let mut diagnostics = Vec::new();
        let result: Result<Vec<u32>, _> = collect_provider_results(
            [
                ("dxva2", Err(call_error("dxva2"))),
                ("IGCL", Err(missing_library("Intel IGCL"))),
            ],
            &mut |warning| diagnostics.push(warning),
        );
        assert!(matches!(
            result,
            Err(WindowsError::Call {
                provider: "dxva2",
                ..
            })
        ));
        assert_eq!(diagnostics.len(), 2);
    }
}
