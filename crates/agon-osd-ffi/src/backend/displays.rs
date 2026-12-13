use crate::error::ApiError;
use agon_osd::{DdcTransport, DisplayInfo, Osd};

pub(crate) struct Displays<T> {
    entries: Vec<(DisplayInfo, Osd<T>)>,
}

impl<T: DdcTransport> Displays<T> {
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub(crate) fn replace(&mut self, displays: Vec<(DisplayInfo, T)>) {
        self.entries = displays
            .into_iter()
            .map(|(info, display)| (info, Osd::new(display)))
            .collect();
    }

    pub(crate) fn infos(&self) -> Vec<DisplayInfo> {
        self.entries.iter().map(|(info, _)| info.clone()).collect()
    }

    pub(crate) fn display(&mut self, id: &str) -> Result<&mut Osd<T>, ApiError> {
        let index = exact_index(self.entries.iter().map(|(info, _)| info), id)?;
        Ok(&mut self.entries[index].1)
    }
}

fn exact_index<'a>(
    infos: impl IntoIterator<Item = &'a DisplayInfo>,
    id: &str,
) -> Result<usize, ApiError> {
    let mut matches = infos
        .into_iter()
        .enumerate()
        .filter(|(_, info)| crate::abi::escape_nul(info.id()) == id);
    let index = matches.next().map(|(index, _)| index).ok_or_else(|| {
        ApiError::new(
            crate::error::DISPLAY_NOT_FOUND,
            format!("display not found: {id}"),
        )
    })?;
    if matches.next().is_some() {
        return Err(ApiError::internal(format!("duplicate display ID: {id}")));
    }
    Ok(index)
}

#[cfg(test)]
mod tests;
