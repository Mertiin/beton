use beton::SceneFile;
use std::collections::VecDeque;

#[derive(Default)]
pub struct History {
    undo: VecDeque<SceneFile>,
    redo: Vec<SceneFile>,
}

impl History {
    pub fn record(&mut self, current: &mut SceneFile, next: SceneFile) {
        if *current == next {
            return;
        }
        self.redo.clear();
        if self.undo.len() == 64 {
            self.undo.pop_front();
        }
        self.undo.push_back(std::mem::replace(current, next));
    }

    pub fn restore(
        &mut self,
        current: &mut SceneFile,
        redo: bool,
        apply: impl FnOnce(&SceneFile) -> Result<(), String>,
    ) -> Result<(), String> {
        // Keep both stacks intact if a plugin or texture is unavailable.
        if redo {
            apply(self.redo.last().ok_or("Nothing to redo")?)?;
            self.undo
                .push_back(std::mem::replace(current, self.redo.pop().unwrap()));
        } else {
            apply(self.undo.back().ok_or("Nothing to undo")?)?;
            self.redo
                .push(std::mem::replace(current, self.undo.pop_back().unwrap()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_restore_is_retryable_and_new_edits_discard_redo() {
        let mut history = History::default();
        let mut current = SceneFile::default();
        let scene =
            SceneFile::from_json(include_str!("../project/scenes/main.scene.json")).unwrap();
        history.record(&mut current, scene.clone());
        history.record(&mut current, scene.clone());
        assert!(history
            .restore(&mut current, false, |_| Err("missing".into()))
            .is_err());
        assert_eq!(current, scene);
        history.restore(&mut current, false, |_| Ok(())).unwrap();
        assert!(current.objects.is_empty());
        history.restore(&mut current, true, |_| Ok(())).unwrap();
        assert_eq!(current, scene);
        history.restore(&mut current, false, |_| Ok(())).unwrap();
        history.record(&mut current, scene);
        assert!(history.restore(&mut current, true, |_| Ok(())).is_err());
    }
}
