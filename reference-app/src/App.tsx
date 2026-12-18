import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { AppShell } from '@/components/layout/AppShell';
import { VaultProvider } from '@/context/VaultContext';
import { PlaygroundProvider } from '@/context/PlaygroundContext';
import { BrowseTopicsPage } from '@/pages/BrowseTopicsPage';
import { ComparisonsPage } from '@/pages/ComparisonsPage';
import { ContentStudioPage } from '@/pages/ContentStudioPage';
import { DashboardPage } from '@/pages/DashboardPage';
import { ErrorsPage } from '@/pages/ErrorsPage';
import { BookmarksPage, NotesPage, RecentPage, SettingsPage } from '@/pages/PkmPages';
import { PlaygroundPage } from '@/pages/PlaygroundPage';
import { ProjectsPage } from '@/pages/ProjectsPage';
import { SearchPage } from '@/pages/SearchPage';
import { SnippetsPage } from '@/pages/SnippetsPage';
import { SyntaxPage } from '@/pages/SyntaxPage';
import { TopicPage } from '@/pages/TopicPage';

export function App() {
  return (
    <VaultProvider>
      <PlaygroundProvider>
        <BrowserRouter>
          <AppShell>
            <Routes>
              <Route path="/" element={<DashboardPage />} />
              <Route path="/search" element={<SearchPage />} />
              <Route path="/topics" element={<BrowseTopicsPage />} />
              <Route path="/topics/:topicId" element={<TopicPage />} />
              <Route path="/category/:categoryId" element={<BrowseTopicsPage />} />
              <Route path="/projects" element={<ProjectsPage />} />
              <Route path="/projects/:projectId" element={<ProjectsPage />} />
              <Route path="/syntax" element={<SyntaxPage />} />
              <Route path="/comparisons" element={<ComparisonsPage />} />
              <Route path="/comparisons/:comparisonId" element={<ComparisonsPage />} />
              <Route path="/errors" element={<ErrorsPage />} />
              <Route path="/errors/:errorId" element={<ErrorsPage />} />
              <Route path="/snippets" element={<SnippetsPage />} />
              <Route path="/playground" element={<PlaygroundPage />} />
              <Route path="/bookmarks" element={<BookmarksPage />} />
              <Route path="/recent" element={<RecentPage />} />
              <Route path="/notes" element={<NotesPage />} />
              <Route path="/studio" element={<ContentStudioPage />} />
              <Route path="/settings" element={<SettingsPage />} />
              <Route path="*" element={<Navigate to="/" replace />} />
            </Routes>
          </AppShell>
        </BrowserRouter>
      </PlaygroundProvider>
    </VaultProvider>
  );
}
export default App;
