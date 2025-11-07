#[cfg(feature = "local-docs")]
use anyhow::{Context, Result};
#[cfg(feature = "local-docs")]
use std::path::Path;
#[cfg(feature = "local-docs")]
use tantivy::schema::*;
#[cfg(feature = "local-docs")]
use tantivy::{Index, IndexWriter};
#[cfg(feature = "local-docs")]
use walkdir::WalkDir;

/// Indexes local documentation files for fast searching
#[cfg(feature = "local-docs")]
pub struct LocalDocIndexer {
    index: Index,
    schema: Schema,
}

#[cfg(feature = "local-docs")]
impl LocalDocIndexer {
    /// Creates a new local documentation indexer
    pub fn new(index_path: &Path) -> Result<Self> {
        let mut schema_builder = Schema::builder();

        schema_builder.add_text_field("id", TEXT | STORED);
        schema_builder.add_text_field("title", TEXT | STORED);
        schema_builder.add_text_field("description", TEXT | STORED);
        schema_builder.add_text_field("content", TEXT);
        schema_builder.add_text_field("path", STORED);
        schema_builder.add_u64_field("last_modified", STORED);

        let schema = schema_builder.build();

        let index = if index_path.exists() {
            Index::open_in_dir(index_path)
                .context("Failed to open existing index")?
        } else {
            std::fs::create_dir_all(index_path)
                .context("Failed to create index directory")?;
            Index::create_in_dir(index_path, schema.clone())
                .context("Failed to create index")?
        };

        Ok(Self { index, schema })
    }

    /// Indexes documentation files from a directory
    pub fn index_directory(&mut self, docs_path: &Path) -> Result<usize> {
        let mut writer: IndexWriter = self.index.writer(50_000_000)?;
        let mut indexed_count = 0;

        let id_field = self.schema.get_field("id").unwrap();
        let title_field = self.schema.get_field("title").unwrap();
        let description_field = self.schema.get_field("description").unwrap();
        let content_field = self.schema.get_field("content").unwrap();
        let path_field = self.schema.get_field("path").unwrap();
        let last_modified_field = self.schema.get_field("last_modified").unwrap();

        for entry in WalkDir::new(docs_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Only index markdown, text, and documentation files
            if !path.is_file() {
                continue;
            }

            let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if !matches!(extension, "md" | "txt" | "rst" | "adoc" | "html") {
                continue;
            }

            if let Ok(content) = std::fs::read_to_string(path) {
                let metadata = std::fs::metadata(path)?;
                let last_modified = metadata
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_secs();

                // Extract title from first line or filename
                let title = content
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim_start_matches('#')
                    .trim()
                    .to_string();

                let title = if title.is_empty() {
                    path.file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Untitled")
                        .to_string()
                } else {
                    title
                };

                // Extract description from content (first paragraph)
                let description = content
                    .lines()
                    .skip_while(|line| line.trim().starts_with('#'))
                    .find(|line| !line.trim().is_empty())
                    .unwrap_or("")
                    .chars()
                    .take(200)
                    .collect::<String>();

                // Generate ID from path
                let id = path
                    .strip_prefix(docs_path)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .replace('\\', "/");

                let doc = tantivy::doc!(
                    id_field => id.as_str(),
                    title_field => title.as_str(),
                    description_field => description.as_str(),
                    content_field => content.as_str(),
                    path_field => path.to_string_lossy().as_ref(),
                    last_modified_field => last_modified
                );

                writer.add_document(doc)?;
                indexed_count += 1;

                if indexed_count % 100 == 0 {
                    tracing::info!("Indexed {} documents", indexed_count);
                }
            }
        }

        writer.commit()?;
        tracing::info!("Finished indexing {} documents", indexed_count);

        Ok(indexed_count)
    }

    /// Gets the underlying index
    pub fn index(&self) -> &Index {
        &self.index
    }
}

#[cfg(not(feature = "local-docs"))]
pub struct LocalDocIndexer;

#[cfg(not(feature = "local-docs"))]
impl LocalDocIndexer {
    pub fn new(_index_path: &std::path::Path) -> anyhow::Result<Self> {
        anyhow::bail!("Local documentation indexing is not enabled. Enable the 'local-docs' feature.")
    }
}
