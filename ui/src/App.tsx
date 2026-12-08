import { useEffect, useMemo, useState } from "react";
import { Channel, invoke } from "@tauri-apps/api/core";
import "./styles.css";

type JobEvent =
  | { type: "started"; job_id: string }
  | { type: "stage"; stage: string }
  | { type: "progress"; stage: string; done: number; total: number | null }
  | { type: "partial"; text: string }
  | { type: "done"; note_id: number; elapsed_ms: number }
  | { type: "failed"; message: string }
  | { type: "cancelled" };

type Note = { id: number | null; title: string; body: string; tags: string[]; created_at_ms: number; updated_at_ms: number };
type Course = { id: number; title: string; description: string; created_at_ms: number; updated_at_ms: number };
type Lesson = { id: number; course_id: number | null; title: string; source_kind: string; source_uri: string; status: string; note_id: number | null; error: string | null; progress_pct: number; created_at_ms: number; updated_at_ms: number; section_id?: number | null; position?: number };
type Section = { id:number; course_id:number; title:string; position:number };
type Topic = { id:number; lesson_id:number; title:string; position:number };
type ImportEvent =
  | { type: "started"; job_id: string; course_id: number; total: number }
  | { type: "item_started"; index: number; lesson_id: number; source: string }
  | { type: "item_progress"; index: number; lesson_id: number; progress_pct: number; message: string }
  | { type: "item_done"; index: number; lesson_id: number; note_id: number | null }
  | { type: "item_failed"; index: number; lesson_id: number; message: string }
  | { type: "done"; course_id: number; succeeded: number; failed: number; skipped: number };

type Chat = { id: number; title: string; kind: "course" | "general"; course_id: number | null; pinned: boolean; archived: boolean; created_at_ms: number; updated_at_ms: number };
type Msg = { id: number; conversation_id: number; role: "user" | "assistant" | "system"; content: string; provenance: string; created_at_ms: number };
type ChatEvent = { type: "started"; job_id: string } | { type: "token"; text: string } | { type: "done"; message_id: number } | { type: "failed"; message: string } | { type: "cancelled" };
type View = "lesson" | "note" | "import" | "chat" | "home";

function CodePanel({ title, lang, code, provenance }: { title: string; lang: string; code: string; provenance: string }) {
  const [expanded, setExpanded] = useState(false);
  return (
    <div className={`code-panel ${expanded ? "" : "compact"}`}>
      <div className="code-panel-head">
        <div className="code-panel-title"><strong>{title}</strong><span>{lang}</span><span className="pill">{provenance}</span></div>
        <div className="row">
          <button className="secondary small" onClick={() => navigator.clipboard?.writeText(code)}>Copy</button>
          <button className="secondary small" onClick={() => setExpanded(v => !v)}>{expanded ? "Collapse" : "Expand"}</button>
        </div>
      </div>
      <pre><code>{code}</code></pre>
    </div>
  );
}

export default function App() {
  const [leftOpen, setLeftOpen] = useState(true);
  const [rightOpen, setRightOpen] = useState(true);
  const [view, setView] = useState<View>("home");
  const [status, setStatus] = useState("Ready.");
  const [log, setLog] = useState<string[]>([]);

  const [notes, setNotes] = useState<Note[]>([]);
  const [selectedNote, setSelectedNote] = useState<Note | null>(null);
  const [query, setQuery] = useState("");
  const [exportPath, setExportPath] = useState("");

  const [source, setSource] = useState("");
  const [jobTitle, setJobTitle] = useState("");
  const [language, setLanguage] = useState("en");
  const [jobId, setJobId] = useState<string | null>(null);

  const [courses, setCourses] = useState<Course[]>([]);
  const [lessons, setLessons] = useState<Lesson[]>([]);
  const [selectedCourseId, setSelectedCourseId] = useState<number | null>(null);
  const [selectedLesson, setSelectedLesson] = useState<Lesson | null>(null);
  const [courseTitle, setCourseTitle] = useState("My Course");
  const [importText, setImportText] = useState("");
  const [importStatus, setImportStatus] = useState("No import running.");

  const [chats, setChats] = useState<Chat[]>([]);
  const [activeChatId, setActiveChatId] = useState<number | null>(null);
  const [messages, setMessages] = useState<Msg[]>([]);
  const [chatInput, setChatInput] = useState("");
  const [streamingText, setStreamingText] = useState("");
  const [chatJobId, setChatJobId] = useState<string | null>(null);
  const [lessonMarkdown, setLessonMarkdown] = useState<string>("");
  const [studyItems, setStudyItems] = useState<any[]>([]);
  const [lessonProgress, setLessonProgress] = useState<{ completed: boolean; last_score: number | null; notes: string } | null>(null);
  const [newCardFront, setNewCardFront] = useState("");
  const [newCardBack, setNewCardBack] = useState("");
  const [newCardKind, setNewCardKind] = useState("flashcard");
  const [sections, setSections] = useState<Section[]>([]);
  const [topics, setTopics] = useState<Topic[]>([]);
  const [newSectionTitle, setNewSectionTitle] = useState("");
  const [newTopicTitle, setNewTopicTitle] = useState("");
  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<any[]>([]);

  const append = (line: string) => setLog((p) => [...p.slice(-200), line]);

  async function refreshNotes(q = "") {
    try {
      const cmd = q.trim() ? "search_notes" : "list_notes";
      const args = q.trim() ? { query: q, limit: 100 } : { limit: 100 };
      setNotes(await invoke<Note[]>(cmd, args));
    } catch (e) { append(`notes error: ${String(e)}`); }
  }
  async function refreshCourses() {
    try {
      const result = await invoke<Course[]>("list_courses", { limit: 100 });
      setCourses(result);
      if (selectedCourseId == null && result.length > 0) setSelectedCourseId(result[0].id);
    } catch (e) { append(`courses error: ${String(e)}`); }
  }
  async function refreshLessons(courseId: number | null) {
    try { setLessons(await invoke<Lesson[]>("list_lessons", { courseId: courseId ?? null, limit: 500 })); }
    catch (e) { append(`lessons error: ${String(e)}`); }
  }
  async function loadSections(courseId: number) {
    try { setSections(await invoke<Section[]>("list_sections", { courseId })); } catch { setSections([]); }
  }
  async function loadTopics(lessonId: number) {
    try { setTopics(await invoke<Topic[]>("list_topics", { lessonId })); } catch { setTopics([]); }
  }
  async function refreshChats() {
    try { const r = await invoke<Chat[]>("list_conversations", { courseId: null, includeArchived: false, limit: 200 }); setChats(r); }
    catch (e) { append(`chats error: ${String(e)}`); }
  }
  async function loadMessages(conversationId: number | null) {
    if (conversationId == null) { setMessages([]); return; }
    try { setMessages(await invoke<Msg[]>("list_messages", { conversationId, limit: 1000 })); }
    catch (e) { append(`messages error: ${String(e)}`); }
  }
  useEffect(() => { refreshNotes(); refreshCourses(); refreshChats(); }, []);
  useEffect(() => { refreshLessons(selectedCourseId); if (selectedCourseId) { void loadSections(selectedCourseId); } else { setSections([]); } }, [selectedCourseId]);
  useEffect(() => { void loadMessages(activeChatId); }, [activeChatId]);

  const selectedCourse = useMemo(() => courses.find(c => c.id === selectedCourseId) ?? null, [courses, selectedCourseId]);
  const activeChat = useMemo(() => chats.find(c => c.id === activeChatId) ?? null, [chats, activeChatId]);
  const courseLessons = useMemo(() => lessons.filter(l => l.course_id === selectedCourseId), [lessons, selectedCourseId]);

  async function startJob() {
    if (!source.trim()) { setStatus("Enter a local media file path."); return; }
    const channel = new Channel<JobEvent>();
    channel.onmessage = async (event) => {
      switch (event.type) {
        case "started": setJobId(event.job_id); setStatus(`Running (${event.job_id})...`); append(`started ${event.job_id}`); break;
        case "stage": setStatus(`Stage: ${event.stage}`); append(`stage: ${event.stage}`); break;
        case "progress": append(`progress: ${event.stage} ${event.done}/${event.total ?? "?"}`); break;
        case "partial": append(event.text); break;
        case "done":
          append(`done: note ${event.note_id} in ${event.elapsed_ms} ms`);
          setStatus(`Done. Saved note ${event.note_id}.`); setJobId(null); await refreshNotes(query);
          try { const note = await invoke<Note | null>("get_note", { id: event.note_id }); if (note) { setSelectedNote(note); setView("note"); } } catch {}
          break;
        case "failed": append(`failed: ${event.message}`); setStatus(`Failed: ${event.message}`); setJobId(null); break;
        case "cancelled": append("cancelled"); setStatus("Cancelled."); setJobId(null); break;
      }
    };
    try {
      setLog([]);
      const id = await invoke<string>("start_job", { request: { source: source.trim(), language: language.trim() || null, title: jobTitle.trim() || null, llm: false }, onEvent: channel });
      append(`queued ${id}`);
    } catch (error) { append(`invoke failed: ${String(error)}`); setStatus(`Failed: ${String(error)}`); }
  }
  async function cancelJob() { if (!jobId) return; const cancelled = await invoke<boolean>("cancel_job", { jobId }); append(cancelled ? `cancel requested for ${jobId}` : `job ${jobId} already finished`); }
  async function openNote(id: number | null) { if (id == null) return; try { const note = await invoke<Note | null>("get_note", { id }); setSelectedNote(note); if (note) setExportPath(defaultExportPath(note)); setView("note"); } catch (e) { append(`open error: ${String(e)}`); } }
  async function deleteNote(id: number | null) { if (id == null) return; if (!confirm("Delete this note?")) return; try { await invoke<boolean>("delete_note", { id }); if (selectedNote?.id === id) setSelectedNote(null); await refreshNotes(query); } catch (e) { append(`delete error: ${String(e)}`); } }
  async function exportSelectedNote() { if (!selectedNote?.id) return; if (!exportPath.trim()) { setStatus("Enter an export path."); return; } try { const out = await invoke<string>("export_note", { id: selectedNote.id, destination: exportPath.trim(), format: exportPath.toLowerCase().endsWith('.txt') ? 'text' : 'markdown' }); setStatus(`Exported to ${out}`); append(`exported: ${out}`); } catch (e) { setStatus(`Export failed: ${String(e)}`); } }
  async function exportCourse(kind: "pdf" | "pptx") {
    if (!selectedCourseId) { setStatus("Select a course first."); return; }
    const base = (exportPath.trim() || "C:/Users/tarek/Downloads/venator-course.md").replace(/\.[^/.]+$/i, "");
    const dest = `${base}.${kind}`;
    try {
      const cmd = kind === "pdf" ? "export_pdf" : "export_pptx";
      const out = await invoke<string>(cmd, { request: { note_id: null, lesson_id: null, course_id: selectedCourseId, destination: dest } });
      setStatus(`Course ${kind.toUpperCase()} exported: ${out}`);
      append(`course ${kind} exported: ${out}`);
    } catch (e) { setStatus(`Course ${kind.toUpperCase()} export failed: ${String(e)}`); }
  }

  async function startImport() {
    const sources = importText.split(/\r?\n/).map(s => s.trim()).filter(Boolean);
    if (sources.length === 0) { setImportStatus("Enter one or more local paths / URLs / text:... lines."); return; }
    const channel = new Channel<ImportEvent>();
    let currentCourseId: number | null = selectedCourseId;
    channel.onmessage = async (event) => {
      switch (event.type) {
        case "started": currentCourseId = event.course_id; setImportStatus(`Import started (job ${event.job_id}, ${event.total} items)`); setSelectedCourseId(event.course_id); append(`import started: ${event.total} items`); await refreshCourses(); await refreshLessons(event.course_id); await loadSections(event.course_id); break;
        case "item_started": setImportStatus(`Processing item ${event.index + 1}: ${event.source}`); append(`item ${event.index + 1} started`); break;
        case "item_progress": setImportStatus(`Item ${event.index + 1}: ${event.message} (${event.progress_pct}%)`); await refreshLessons(currentCourseId); break;
        case "item_done": append(`item ${event.index + 1} done (lesson ${event.lesson_id}, note ${event.note_id ?? "none"})`); await refreshLessons(currentCourseId); await refreshNotes(query); break;
        case "item_failed": append(`item ${event.index + 1} failed: ${event.message}`); await refreshLessons(currentCourseId); break;
        case "done": setImportStatus(`Import finished: ${event.succeeded} succeeded, ${event.failed} failed${event.skipped ? `, ${event.skipped} already present` : ""}.`); await refreshLessons(event.course_id); await refreshNotes(query); await refreshCourses(); break;
      }
    };
    try { const id = await invoke<string>("import_sources", { request: { courseId: selectedCourseId, courseTitle: courseTitle.trim() || "Imported Course", sources }, onEvent: channel }); append(`import queued ${id}`); }
    catch (e) { setImportStatus(`Import failed: ${String(e)}`); append(`import invoke failed: ${String(e)}`); }
  }

  async function createCourseQuick() {
    try { const c = await invoke<Course>("create_course", { request: { title: courseTitle.trim() || "New Course", description: "" } }); await refreshCourses(); setSelectedCourseId(c.id); setView("import"); }
    catch (e) { append(`create course error: ${String(e)}`); }
  }

  async function newChat(courseId: number | null) {
    try {
      const c = await invoke<Chat>("create_conversation", { request: { title: courseId ? "New course chat" : "New general chat", kind: courseId ? "course" : "general", courseId } });
      await refreshChats();
      setActiveChatId(c.id);
      setView("chat");
    } catch (e) { append(`create chat error: ${String(e)}`); }
  }
  async function sendChat() {
    const text = chatInput.trim(); if (!text || !activeChat) return;
    setChatInput("");
    try {
      await invoke<Msg>("add_message", { request: { conversationId: activeChat.id, role: "user", content: text, provenance: "user_provided" } });
      if (activeChat.title === "New general chat" || activeChat.title === "New course chat") {
        try { await invoke<Chat>("rename_conversation", { id: activeChat.id, title: text.slice(0, 40) }); } catch {}
      }
      await loadMessages(activeChat.id);
      await refreshChats();

      const st = await invoke<{enabled: boolean; name: string}>("llm_status");
      if (!st.enabled) {
        setStatus("No real local LLM backend is configured. Message saved; no fake AI reply generated.");
        return;
      }
      setStatus("Generating local AI reply...");
      setStreamingText("");
      const channel = new Channel<ChatEvent>((event) => {
        if (event.type === "started") { setChatJobId(event.job_id); append(`[chat:${event.job_id}] started`); }
        else if (event.type === "token") { setStreamingText(prev => prev + event.text); }
        else if (event.type === "done") { append(`[chat] done message=${event.message_id}`); setStreamingText(""); setChatJobId(null); void loadMessages(activeChat.id); void refreshChats(); setStatus("AI reply ready (local model)."); }
        else if (event.type === "cancelled") { append(`[chat] cancelled`); setStreamingText(""); setChatJobId(null); void loadMessages(activeChat.id); setStatus("Generation cancelled."); }
        else if (event.type === "failed") { append(`[chat] failed: ${event.message}`); setStreamingText(""); setChatJobId(null); setStatus(`AI error: ${event.message}`); }
      });
      await invoke<string>("generate_chat_reply", { request: { conversationId: activeChat.id, prompt: text }, onEvent: channel });
    } catch (e) { append(`send error: ${String(e)}`); setStatus(`Send failed: ${String(e)}`); setChatJobId(null); setStreamingText(""); }
  }
  async function renameChat(id: number, title: string) { try { await invoke<Chat>("rename_conversation", { id, title }); await refreshChats(); } catch (e) { append(`rename error: ${String(e)}`); } }
  async function togglePin(id: number, pinned: boolean) { try { await invoke<Chat>("set_conversation_flags", { id, pinned: !pinned, archived: null }); await refreshChats(); } catch (e) { append(`pin error: ${String(e)}`); } }
  async function toggleArchive(id: number, archived: boolean) { try { await invoke<Chat>("set_conversation_flags", { id, pinned: null, archived: !archived }); await refreshChats(); } catch (e) { append(`archive error: ${String(e)}`); } }
  async function removeChat(id: number) { if (!confirm("Delete this conversation?")) return; try { await invoke<boolean>("delete_conversation", { id }); if (activeChatId === id) { setActiveChatId(null); setMessages([]); } await refreshChats(); } catch (e) { append(`delete chat error: ${String(e)}`); } }

  async function loadLessonMarkdown(noteId: number) {
    try { const md = await invoke<string>("get_lesson_markdown", { noteId }); setLessonMarkdown(md); setStatus("Structured lesson view loaded."); }
    catch (e) { setStatus(`Lesson view error: ${String(e)}`); }
  }
  async function refreshLessonArtifact(lessonId: number) {
    try { const a = await invoke<any>("generate_lesson_artifact", { lessonId }); setLessonMarkdown(a.content); setStatus(`Lesson artifact saved (v${a.version}, ${a.provenance}).`); }
    catch (e) { setStatus(`Lesson artifact error: ${String(e)}`); }
  }
  async function enrichLesson(lessonId: number) {
    try {
      setStatus("Running local AI enrichment...");
      setStreamingText("");
      const channel = new Channel<ChatEvent>((event) => {
        if (event.type === "started") { setChatJobId(event.job_id); }
        else if (event.type === "token") { setStreamingText(prev => prev + event.text); }
        else if (event.type === "done") { setChatJobId(null); setStatus("AI enrichment saved (ai_generated)."); void loadLatestArtifact(lessonId, "ai_enrichment"); }
        else if (event.type === "cancelled") { setChatJobId(null); setStatus("AI enrichment cancelled."); }
        else if (event.type === "failed") { setChatJobId(null); setStatus(`AI enrichment failed: ${event.message}`); }
      });
      await invoke<string>("enrich_lesson_with_ai", { lessonId, onEvent: channel });
    } catch (e) { setStatus(`AI enrichment error: ${String(e)}`); setChatJobId(null); }
  }
  async function loadLatestArtifact(lessonId: number, kind: string) {
    try { const a = await invoke<any | null>("get_latest_lesson_artifact", { lessonId, kind }); if (a?.content) { if(kind==='lesson_markdown') setLessonMarkdown(a.content); else setStreamingText(a.content); } } catch {}
  }
  async function loadStudyItems(lessonId: number) {
    try { const items = await invoke<any[]>("list_study_items", { lessonId, courseId: null, kind: null, limit: 100 }); setStudyItems(items); } catch {}
  }
  async function loadLessonProgress(lessonId: number) {
    try { setLessonProgress(await invoke<any | null>("get_lesson_progress_cmd", { lessonId })); }
    catch { setLessonProgress(null); }
  }
  async function addStudyItem() {
    const front = newCardFront.trim();
    if (!front) { setStatus("Enter a prompt or bookmark title first."); return; }
    if (!selectedLesson && !selectedNote) { setStatus("Open a lesson or note first."); return; }
    try {
      const lessonId = selectedLesson?.id ?? null;
      const courseId = selectedLesson?.course_id ?? selectedCourseId ?? null;
      await invoke("save_study_item", {
        request: {
          id: null,
          lesson_id: lessonId,
          course_id: courseId,
          kind: newCardKind,
          front,
          back: newCardBack.trim(),
          options: null,
          answer: null,
          provenance: "user_provided",
          status: "active",
        },
      });
      setNewCardFront("");
      setNewCardBack("");
      if (lessonId) await loadStudyItems(lessonId);
      setStatus(`Saved ${newCardKind}.`);
    } catch (e) { setStatus(`Save study item failed: ${String(e)}`); }
  }
  async function createSection() {
    if (!selectedCourseId || !newSectionTitle.trim()) return;
    try {
      await invoke("save_section", { request: { id: null, course_id: selectedCourseId, title: newSectionTitle.trim(), position: sections.length } });
      setNewSectionTitle(""); await loadSections(selectedCourseId);
    } catch(e) { setStatus(`Section error: ${String(e)}`); }
  }
  async function deleteSection(id:number) {
    if (!selectedCourseId) return;
    try { await invoke("delete_section", { sectionId: id }); await loadSections(selectedCourseId); await refreshLessons(selectedCourseId); } catch(e){ setStatus(`Delete section failed: ${String(e)}`); }
  }
  async function createTopic() {
    if (!selectedLesson || !newTopicTitle.trim()) return;
    try { await invoke("save_topic", { request: { id:null, lesson_id:selectedLesson.id, title:newTopicTitle.trim(), position: topics.length } }); setNewTopicTitle(""); await loadTopics(selectedLesson.id); } catch(e){ setStatus(`Topic error: ${String(e)}`); }
  }
  async function deleteTopic(id:number) {
    if (!selectedLesson) return;
    try { await invoke("delete_topic", { topicId: id }); await loadTopics(selectedLesson.id); } catch(e){ setStatus(`Delete topic failed: ${String(e)}`); }
  }
  async function moveLessonToSection(lessonId:number, sectionId:number|null) {
    try { await invoke("move_lesson", { lessonId, sectionId, position: null }); if (selectedCourseId) await refreshLessons(selectedCourseId); } catch(e){ setStatus(`Move lesson failed: ${String(e)}`); }
  }
  async function runSearch() {
    const q = searchQuery.trim(); if (!q) { setSearchResults([]); return; }
    try { const r = await invoke<any[]>("search_content", { query: q, limit: 30 }); setSearchResults(r); } catch(e){ setStatus(`Search failed: ${String(e)}`); }
  }
  async function generateFlashcards() {
    const noteId = selectedLesson?.note_id ?? selectedNote?.id;
    if (!noteId) { setStatus("Select a lesson with a linked note first."); return; }
    try { const items = await invoke<any[]>("generate_quiz_from_note", { noteId, lessonId: selectedLesson?.id ?? null, courseId: selectedLesson?.course_id ?? null }); setStudyItems(items); setStatus(`Generated ${items.length} source-derived study items.`); } catch(e){ setStatus(`Study generation failed: ${String(e)}`); }
  }
  async function markLessonCompleted(completed: boolean) {
    if (!selectedLesson) return;
    try {
      await invoke<boolean>("set_lesson_progress", { lessonId: selectedLesson.id, completed, lastScore: null, notes: null });
      await loadLessonProgress(selectedLesson.id);
      setSelectedLesson({ ...selectedLesson, progress_pct: completed ? 100 : 0 });
      if (selectedCourseId) await refreshLessons(selectedCourseId);
      setStatus(completed ? "Lesson marked complete." : "Lesson marked incomplete.");
    } catch(e){ setStatus(`Progress error: ${String(e)}`); }
  }
  function openLesson(l: Lesson) { setSelectedLesson(l); setLessonMarkdown(""); setStreamingText(""); setStudyItems([]); setTopics([]); setLessonProgress(null); setView("lesson"); if (l.note_id) { void openNote(l.note_id); void loadLessonMarkdown(l.note_id); } void loadLatestArtifact(l.id, "lesson_markdown"); void loadLatestArtifact(l.id, "ai_enrichment"); void loadStudyItems(l.id); void loadTopics(l.id); void loadLessonProgress(l.id); }

  return (
    <div className="app">
      <div className="topbar">
        <div className="brand"><h1>VENATOR</h1><span>Local-first AI Learning Workspace</span></div>
        <div className="topbar-actions">
          <button className="ghost small" onClick={() => setLeftOpen(v => !v)}>{leftOpen ? "Hide sidebar" : "Show sidebar"}</button>
          <button className="ghost small" onClick={() => setRightOpen(v => !v)}>{rightOpen ? "Hide tools" : "Show tools"}</button>
        </div>
      </div>

      <div className={`workspace ${leftOpen ? "" : "left-collapsed"} ${rightOpen ? "" : "right-collapsed"}`}>
        <aside className="sidebar">
          {leftOpen ? (
            <>
              <div className="panel-header"><h2>Projects & Chats</h2><button className="ghost small" onClick={() => void newChat(null)}>+ Chat</button></div>
              <div className="panel-body">
                <div className="nav-section">
                  <div className="row" style={{marginBottom:10}}>
                    <button className="secondary small" onClick={createCourseQuick}>New Project</button>
                    <button className="secondary small" onClick={() => setView("import")}>Import</button>
                  </div>
                  <input placeholder="Search notes / projects..." value={query} onChange={e => setQuery(e.target.value)} onKeyDown={e => { if (e.key === "Enter") void refreshNotes(query); }} />
                </div>

                <div className="nav-section">
                  <p className="nav-section-title">Courses <span>{courses.length}</span></p>
                  {courses.map(c => (
                    <div className="course-block" key={c.id}>
                      <div className="course-head" onClick={() => { setSelectedCourseId(c.id); setView("import"); }}>
                        <span className="dot ok" />
                        <div className="course-name">{c.title}</div>
                        <button className="ghost small" onClick={(e) => { e.stopPropagation(); newChat(c.id); }}>+</button>
                      </div>
                      {selectedCourseId === c.id && (
                        <div className="course-lessons">
                          <div className="lesson-link" onClick={() => { setSelectedCourseId(c.id); setView("import"); void loadSections(c.id); }}>Course overview / import</div>
                          {courseLessons.map(l => (
                            <div key={l.id} className={`lesson-link ${selectedLesson?.id===l.id?"active":""}`} onClick={() => openLesson(l)}>
                              {l.title} <span className="meta">· {l.status}</span>
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  ))}
                  {courses.length === 0 && <div className="meta">No courses yet. Create one or import sources.</div>}
                </div>

                <div className="nav-section">
                  <p className="nav-section-title">Recent chats</p>
                  {chats.slice(0,12).map(c => (
                    <button key={c.id} className={`nav-item ${activeChatId===c.id?"active":""}`} onClick={() => { setActiveChatId(c.id); setView("chat"); }}>
                      <span>{c.kind === "course" ? "◈" : "○"}</span>
                      <span style={{overflow:"hidden",textOverflow:"ellipsis",whiteSpace:"nowrap"}}>{c.title}</span>
                    </button>
                  ))}
                  {chats.length === 0 && <div className="meta">No chats yet. Chats keep independent history; project chats can use project resources.</div>}
                </div>

                <div className="nav-section">
                  <p className="nav-section-title">Saved notes</p>
                  <div className="list">
                    {notes.slice(0,8).map(n => (
                      <button key={String(n.id)} className={`nav-item ${selectedNote?.id===n.id?"active":""}`} onClick={() => openNote(n.id)}>
                        <span>▣</span><span style={{overflow:"hidden",textOverflow:"ellipsis",whiteSpace:"nowrap"}}>{n.title}</span>
                      </button>
                    ))}
                  </div>
                </div>
              </div>
            </>
          ) : (
            <div className="collapsed-rail"><button className="ghost" onClick={() => setLeftOpen(true)}>☰</button><div className="rail-label">PROJECTS</div></div>
          )}
        </aside>

        <main className="main">
          <div className="main-header">
            <h2>{view === "home" ? "Learning Workspace" : view === "import" ? (selectedCourse?.title || "Course Import") : view === "lesson" ? (selectedLesson?.title || "Lesson") : view === "note" ? (selectedNote?.title || "Note") : (activeChat?.title || "Chat")}</h2>
            <p>{view === "home" ? "Local-first workspace. Transcription, import, notes, study tools, and PDF/PPTX export are wired. AI replies appear only when a local model backend is configured." : view === "import" ? "Import local files, direct URLs, or pasted text into a course. Playlist/YouTube extraction requires an approved extractor tool." : view === "lesson" ? "Lesson detail with provenance, linked note, progress, and study actions." : view === "note" ? "Source-derived transcript and deterministic structured notes." : (activeChat?.course_id ? "Project chat (shares project resources, not other chats' history)." : "General chat (independent context).")}</p>
          </div>
          <div className="main-body"><div className="content-wrap">
            {view === "home" && (
              <div className="stack">
                <div className="card"><div className="card-header"><h3>Welcome to VENATOR</h3><span className="pill ok">Local-first</span></div>
                  <div className="card-body">
                    <p className="muted">A premium learning workspace for turning real source material into structured lessons, notes, and study assets. Deterministic processing works without an LLM, GPU, or paid API.</p>
                    <div className="row" style={{marginTop:12}}>
                      <button onClick={() => setView("import")}>Open Course Import</button>
                      <button className="secondary" onClick={() => void newChat(null)}>New General Chat</button>
                      <button className="secondary" onClick={() => { setView("home"); void refreshNotes(); void refreshCourses(); }}>Refresh</button>
                    </div>
                  </div></div>
                <div className="card"><div className="card-header"><h3>Search</h3><span className="pill">Local</span></div>
                  <div className="card-body stack">
                    <div className="row"><input value={searchQuery} onChange={e=>setSearchQuery(e.target.value)} placeholder="Search courses, lessons, notes..." onKeyDown={e=>{ if(e.key==='Enter') void runSearch(); }} /><button className="secondary" onClick={() => void runSearch()}>Search</button></div>
                    {searchResults.length>0 && <ul className="list">{searchResults.map((r:any,i:number)=>(<li key={i} className="list-item"><div><strong>{r.kind}: {r.title}</strong><div className="meta">{r.snippet}</div></div>
                      <div className="row">
                        {r.kind==='note' && r.id ? <button className="secondary small" onClick={()=>openNote(Number(r.id))}>Open</button> : null}
                        {r.kind==='lesson' && r.id ? <button className="secondary small" onClick={async ()=>{ try { const ls = await invoke<Lesson[]>("list_lessons", { courseId: r.course_id ?? null, limit: 500 }); const found = ls.find(x=>x.id===Number(r.id)); if(found){ if(found.course_id) { setSelectedCourseId(found.course_id); await loadSections(found.course_id);} openLesson(found);} else { setStatus('Lesson not found'); } } catch(e){ setStatus(String(e)); } }}>Open</button> : null}
                        {r.kind==='course' && r.id ? <button className="secondary small" onClick={()=>{ setSelectedCourseId(Number(r.id)); setView('import'); void loadSections(Number(r.id)); void refreshLessons(Number(r.id)); }}>Open</button> : null}
                      </div>
                    </li>))}</ul>}
                  </div></div>
                <div className="grid-2">
                  <div className="card"><div className="card-header"><h3>Recent Courses</h3></div><div className="card-body">
                    {courses.length===0 ? <div className="empty">No courses yet.</div> : <ul className="list">{courses.slice(0,5).map(c => <li key={c.id} className="list-item"><div><strong>{c.title}</strong><div className="meta">{lessons.filter(l=>l.course_id===c.id).length} lessons</div></div><button className="secondary small" onClick={() => { setSelectedCourseId(c.id); setView("import"); void loadSections(c.id); }}>Open</button></li>)}</ul>}
                  </div></div>
                  <div className="card"><div className="card-header"><h3>Recent Notes</h3></div><div className="card-body">
                    {notes.length===0 ? <div className="empty">No notes yet.</div> : <ul className="list">{notes.slice(0,5).map(n => <li key={String(n.id)} className="list-item"><div><strong>{n.title}</strong><div className="meta">{n.tags.join(", ") || "note"}</div></div><button className="secondary small" onClick={() => openNote(n.id)}>Open</button></li>)}</ul>}
                  </div></div>
                </div>
                <div className="card"><div className="card-header"><h3>Code panel example (UI component)</h3><span className="pill">Compact / Expandable</span></div>
                  <div className="card-body">
                    <p className="muted">Code is shown as compact panels (not giant blocks). Expand for the larger editor view. Labels distinguish provenance.</p>
                    <CodePanel title="example.rs" lang="rust" provenance="AI-generated example" code={`fn main() {\n    println!(\"Hello, VENATOR\");\n}\n\n// Expand to inspect longer code.\n// Real instructor code will be labeled as source-derived.`} />
                  </div></div>
              </div>
            )}

            {view === "import" && (
              <div className="stack">
                <div className="card"><div className="card-header"><h3>Course Import</h3><span className="pill warn">Real pipeline</span></div>
                  <div className="card-body stack">
                    <div className="grid-2">
                      <label>Course title<input value={courseTitle} onChange={e => setCourseTitle(e.target.value)} placeholder="My course" /></label>
                      <label>Existing course<select value={selectedCourseId ?? ""} onChange={e => { const v = e.target.value ? Number(e.target.value) : null; setSelectedCourseId(v); if (v) { void refreshLessons(v); void loadSections(v); } }}><option value="">(create/use by title)</option>{courses.map(c => <option key={c.id} value={c.id}>{c.title} (#{c.id})</option>)}</select></label>
                    </div>
                    <label>Sources (one per line: local path, direct media URL, or <code>text:...</code>)<textarea rows={6} value={importText} onChange={e => setImportText(e.target.value)} placeholder={"C:\\media\\lesson1.mp4\nhttps://example.com/lesson2.mp3\ntext:Paste lesson notes here"} /></label>
                    <div className="row">
                      <button onClick={startImport}>Import to course</button>
                      <button className="secondary" onClick={createCourseQuick}>Create course</button>
                      <button className="secondary" onClick={() => { void refreshCourses(); void refreshLessons(selectedCourseId); }}>Refresh</button>
                    </div>
                    <p className="status">{importStatus}</p>
                    <p className="meta">Supported now: local files, direct HTTP/HTTPS media URLs (curl resumable download), pasted text. YouTube/playlist page extraction is blocked unless an approved extractor tool is added (no bypass).</p>
                  </div></div>

                <div className="card"><div className="card-header"><h3>Sections {selectedCourse ? `- ${selectedCourse.title}` : ""}</h3><span className="meta">{sections.length} sections</span></div>
                  <div className="card-body stack">
                    <div className="row"><input value={newSectionTitle} onChange={e=>setNewSectionTitle(e.target.value)} placeholder="New section title" /><button className="secondary" onClick={() => void createSection()} disabled={!selectedCourseId}>Add section</button><button className="secondary" onClick={() => { if(selectedCourseId) void loadSections(selectedCourseId); }}>Refresh sections</button></div>
                    {sections.length===0 ? <div className="empty">No sections yet. Lessons can stay unsectioned.</div> : (
                      <ul className="list">{sections.map(s => (
                        <li key={s.id} className="list-item"><div><strong>{s.title}</strong><div className="meta">position {s.position} · id {s.id}</div></div><div className="row"><button className="danger small" onClick={() => void deleteSection(s.id)}>Delete</button></div></li>
                      ))}</ul>
                    )}
                  </div></div>

                <div className="card"><div className="card-header"><h3>Lessons {selectedCourse ? `- ${selectedCourse.title}` : ""}</h3><div className="row"><button className="secondary small" onClick={() => void exportCourse("pdf")} disabled={!selectedCourseId}>Export course PDF</button><button className="secondary small" onClick={() => void exportCourse("pptx")} disabled={!selectedCourseId}>Export course PPTX</button><span className="meta">{courseLessons.length} items</span></div></div>
                  <div className="card-body">
                    {courseLessons.length===0 ? <div className="empty">No lessons in this course yet.</div> : (
                      <ul className="list">{courseLessons.map(l => (
                        <li key={l.id} className={`list-item ${selectedLesson?.id===l.id?"active":""}`}>
                          <div style={{minWidth:0}}>
                            <div className="row" style={{gap:8}}><strong>{l.title}</strong><span className={`pill ${l.status==="ready"?"ok":l.status==="failed"?"err":"warn"}`}>{l.status}</span><span className="pill">{l.progress_pct}%</span></div>
                            <div className="meta">{l.source_kind}{l.section_id ? ` · section #${l.section_id}` : " · unsectioned"}</div>
                            <div className="meta" style={{wordBreak:"break-all"}}>{l.source_uri}</div>
                            {l.error ? <div className="meta" style={{color:"#ffb3b3"}}>Error: {l.error}</div> : null}
                          </div>
                          <div className="row">
                            <select value={l.section_id ?? ""} onChange={e => void moveLessonToSection(l.id, e.target.value ? Number(e.target.value) : null)}>
                              <option value="">Unsectioned</option>
                              {sections.map(sec => <option key={sec.id} value={sec.id}>{sec.title}</option>)}
                            </select>
                            <button className="secondary small" onClick={() => openLesson(l)}>Open</button>
                            {l.note_id ? <button className="secondary small" onClick={() => openNote(l.note_id)}>Note</button> : null}
                          </div>
                        </li>
                      ))}</ul>
                    )}
                  </div></div>
              </div>
            )}

            {view === "lesson" && (
              <div className="stack">
                <div className="card"><div className="card-header"><h3>{selectedLesson?.title || "Lesson"}</h3><span className={`pill ${selectedLesson?.status==="ready"?"ok":selectedLesson?.status==="failed"?"err":"warn"}`}>{selectedLesson?.status || "unknown"}</span>{lessonProgress?.completed ? <span className="pill ok">Completed</span> : null}</div>
                  <div className="card-body">
                    {!selectedLesson ? <div className="empty">Select a lesson.</div> : (
                      <div className="stack">
                        <div className="grid-2">
                          <div><div className="section-label">Source</div><div className="meta" style={{wordBreak:"break-all"}}>{selectedLesson.source_kind}: {selectedLesson.source_uri}</div></div>
                          <div><div className="section-label">Provenance</div><div className="meta">Source-derived content comes from the transcript/notes. AI-generated content is always shown in a separate labeled panel (ai_generated).</div></div>
                        </div>
                        {selectedLesson.error && <div className="meta" style={{color:"#ffb3b3"}}>Error: {selectedLesson.error}</div>}
                        <div className="row">
                           {selectedLesson.note_id ? <button className="secondary" onClick={() => { openNote(selectedLesson.note_id!); void loadLessonMarkdown(selectedLesson.note_id!); }}>Open linked note</button> : <span className="meta">No linked note yet.</span>}
                          <button className="secondary" onClick={() => void refreshLessonArtifact(selectedLesson.id)}>Save/refresh lesson artifact</button>
                          <button className="secondary" onClick={() => void enrichLesson(selectedLesson.id)} disabled={!!chatJobId}>AI enrich (local)</button>
                          <button className="secondary" onClick={() => void markLessonCompleted(!(lessonProgress?.completed ?? false))}>{lessonProgress?.completed ? "Mark incomplete" : "Mark complete"}</button>
                          <button className="secondary" onClick={() => void newChat(selectedLesson.course_id)}>New project chat</button>
                        </div>
                      </div>
                    )}
                  </div></div>
                <div className="card"><div className="card-header"><h3>Lesson content (structured view)</h3><span className="pill">Source-preserving / deterministic</span></div>
                  <div className="card-body">
                    {lessonMarkdown ? <div className="markdown">{lessonMarkdown}</div> : selectedNote ? <div className="markdown">{selectedNote.body}</div> : <div className="empty">No linked note loaded. If this lesson is ready, click “Open linked note”.</div>}
                  </div></div>
                { (view==="lesson" && (streamingText || "").length>0) && <div className="card"><div className="card-header"><h3>AI enrichment (local model)</h3><span className="pill warn">ai_generated</span></div><div className="card-body"><div className="markdown">{streamingText}</div></div></div>}
                {view==="lesson" && <div className="card"><div className="card-header"><h3>Topics</h3><span className="pill">{topics.length}</span></div>
                  <div className="card-body stack">
                    <div className="row"><input value={newTopicTitle} onChange={e=>setNewTopicTitle(e.target.value)} placeholder="New topic title" /><button className="secondary" onClick={() => void createTopic()} disabled={!selectedLesson}>Add topic</button></div>
                    {topics.length===0 ? <div className="empty">No topics yet.</div> : <ul className="list">{topics.map(t => (<li key={t.id} className="list-item"><div><strong>{t.title}</strong><div className="meta">position {t.position}</div></div><button className="danger small" onClick={() => void deleteTopic(t.id)}>Delete</button></li>))}</ul>}
                  </div></div>}
                {view==="lesson" && <div className="card"><div className="card-header"><h3>Study items</h3><span className="pill">{studyItems.length} items</span></div><div className="card-body stack">
                  <div className="row">
                    <select value={newCardKind} onChange={e=>setNewCardKind(e.target.value)}>
                      <option value="flashcard">Flashcard</option>
                      <option value="quiz">Quiz question</option>
                      <option value="bookmark">Bookmark</option>
                      <option value="note">Study note</option>
                    </select>
                    <input value={newCardFront} onChange={e=>setNewCardFront(e.target.value)} placeholder={newCardKind==="bookmark" ? "Bookmark title" : "Prompt / question"} onKeyDown={e=>{ if(e.key==='Enter') void addStudyItem(); }} />
                  </div>
                  {newCardKind!=="bookmark" && <input value={newCardBack} onChange={e=>setNewCardBack(e.target.value)} placeholder="Answer / explanation" />}
                  <div className="row">
                    <button className="secondary" onClick={() => void addStudyItem()}>Add {newCardKind}</button>
                    <button className="secondary" onClick={() => void generateFlashcards()}>Generate from note</button>
                  </div>
                  {studyItems.length===0 ? <div className="empty">No study items yet. Add one above or generate them from the linked note.</div> : <div className="stack">{studyItems.map((it:any)=>(<div key={it.id} className="list-item" style={{display:'block'}}><div className="section-label">{it.kind} <span className="meta">· {it.provenance}</span></div><div><strong>{it.front}</strong></div>{it.back ? <div className="meta">{it.back}</div> : null}</div>))}</div>}
                </div></div>}
              </div>
            )}

            {view === "note" && (
              <div className="stack">
                <div className="card"><div className="card-header"><h3>{selectedNote?.title || "Note"}</h3><div className="row">{selectedNote?.id ? <button className="secondary small" onClick={exportSelectedNote}>Export</button> : null}{selectedNote?.id ? <button className="danger small" onClick={() => deleteNote(selectedNote.id)}>Delete</button> : null}</div></div>
                  <div className="card-body stack">
                    <label>Export path<input value={exportPath} onChange={e => setExportPath(e.target.value)} placeholder="C:\path\to\note.md" /></label>
                    {selectedNote ? <div className="markdown">{selectedNote.body}</div> : <div className="empty">Select a note.</div>}
                  </div></div>
              </div>
            )}

            {view === "chat" && (
              <div className="stack">
                <div className="card"><div className="card-header"><h3>{activeChat?.title || "Chat"}</h3><div className="row"><span className="pill">{activeChat?.kind === "course" ? "Project chat" : "General chat"}</span>{activeChat && <><button className="secondary small" onClick={() => { const t = prompt("Rename conversation", activeChat.title); if(t) void renameChat(activeChat.id, t); }}>Rename</button><button className="secondary small" onClick={() => void togglePin(activeChat.id, activeChat.pinned)}>{activeChat.pinned?"Unpin":"Pin"}</button><button className="secondary small" onClick={() => void toggleArchive(activeChat.id, activeChat.archived)}>{activeChat.archived?"Restore":"Archive"}</button><button className="danger small" onClick={() => void removeChat(activeChat.id)}>Delete</button></>}</div></div>
                  <div className="card-body stack">
                    {!activeChat ? <div className="empty">Select or create a chat.</div> : (
                      <>
                        <div className="stack" style={{minHeight:220}}>
                          {messages.length===0 && <div className="empty">No messages yet. This chat keeps its own history. Project chats can reference project resources; general chats stay independent.</div>}
                          {messages.map((m) => (
                            <div key={m.id} className="list-item" style={{display:"block"}}>
                              <div className="section-label">{m.role === "user" ? "You" : m.role === "assistant" ? "VENATOR" : "System"} <span className="meta">· {m.provenance}</span></div>
                              <div style={{whiteSpace:"pre-wrap"}}>{m.content}</div>
                            </div>
                          ))}
                          {streamingText && (
                            <div className="list-item" style={{display:"block"}}>
                              <div className="section-label">VENATOR <span className="meta">· ai_generated (streaming)</span></div>
                              <div style={{whiteSpace:"pre-wrap"}}>{streamingText}</div>
                            </div>
                          )}
                        </div>
                        <label>Message<textarea rows={4} value={chatInput} onChange={e => setChatInput(e.target.value)} placeholder="Ask about this lesson/course..." /></label>
                        <div className="row">
                          <button onClick={sendChat} disabled={!!chatJobId}>Send</button>
                          <button className="secondary" onClick={() => { if (chatJobId) void invoke<boolean>("cancel_job", { jobId: chatJobId }); }} disabled={!chatJobId}>Cancel</button>
                          <span className="meta">{chatJobId ? "Generating locally..." : "Uses local Qwen when configured; no fake model output."}</span>
                        </div>
                      </>
                    )}
                  </div></div>
              </div>
            )}

          </div></div>
        </main>

        <aside className="rightbar">
          {rightOpen ? (
            <>
              <div className="panel-header"><h2>Creation & Study Tools</h2><span className="pill">Contextual</span></div>
              <div className="panel-body">
                <div className="tool-group"><h3>PDF Studio</h3>
                  <button className="tool-btn" onClick={exportSelectedNote}>Export selected note (Markdown/Text)<span>Real export for the currently selected note.</span></button>
                  <button className="tool-btn" onClick={async () => {
                    try {
                      const noteId = selectedLesson?.note_id ?? selectedNote?.id;
                      if (!noteId && !selectedLesson?.id) { setStatus("Select a lesson or note first."); return; }
                      const dest = (exportPath || 'C:/Users/tarek/Downloads/venator-lesson.pdf').replace(/\.md$/i, '.pdf');
                      const out = await invoke<string>("export_pdf", { request: { noteId: noteId ?? null, lessonId: selectedLesson?.id ?? null, destination: dest } });
                      setStatus(`PDF exported: ${out}`);
                    } catch (e) { setStatus(`PDF export failed: ${String(e)}`); }
                  }}>Lesson/Course PDF export<span>Generates a real local PDF from lesson content (pdfrs). Arabic RTL/shaping may be limited; verify output.</span></button>
                </div>
                <div className="tool-group"><h3>Study Tools</h3>
                  <button className="tool-btn" onClick={() => void generateFlashcards()}>Questions / Flashcards<span>Generates deterministic source-derived flashcards from the linked note.</span></button>
                  <button className="tool-btn" onClick={() => void markLessonCompleted(!(lessonProgress?.completed ?? false))}>{lessonProgress?.completed ? "Mark lesson incomplete" : "Mark lesson complete"}<span>Saves lesson progress in SQLite and shows it on the lesson and course list.</span></button>
                </div>
                <div className="tool-group"><h3>Diagram / PowerPoint</h3>
                  <button className="tool-btn" onClick={() => setStatus("Diagram generation/export is not implemented yet.")}>Diagram Studio<span>Not implemented yet.</span></button>
                  <button className="tool-btn" onClick={async () => {
                    try {
                      const noteId = selectedLesson?.note_id ?? selectedNote?.id;
                      if (!noteId && !selectedLesson?.id) { setStatus("Select a lesson or note first."); return; }
                      const dest = (exportPath || 'C:/Users/tarek/Downloads/venator-lesson.md').replace(/\.[^/.]+$/i, '.pptx');
                      const out = await invoke<string>("export_pptx", { request: { noteId: noteId ?? null, lessonId: selectedLesson?.id ?? null, destination: dest } });
                      setStatus(`PPTX exported: ${out}`);
                    } catch (e) { setStatus(`PPTX export failed: ${String(e)}`); }
                  }}>PowerPoint Studio<span>Generates a real editable PPTX from lesson content.</span></button>
                </div>
                <div className="tool-group"><h3>Quick Transcription</h3>
                  <label>Media file path<input value={source} onChange={e => setSource(e.target.value)} placeholder="C:\path\to\media.mp4" /></label>
                  <label style={{marginTop:8}}>Title<input value={jobTitle} onChange={e => setJobTitle(e.target.value)} placeholder="Optional title" /></label>
                  <label style={{marginTop:8}}>Language<input value={language} onChange={e => setLanguage(e.target.value)} placeholder="en" /></label>
                  <div className="row" style={{marginTop:10}}>
                    <button onClick={startJob} disabled={!!jobId}>Transcribe</button>
                    <button className="secondary" onClick={cancelJob} disabled={!jobId}>Cancel</button>
                  </div>
                  <p className="status">{status}</p>
                </div>
                <div className="tool-group"><h3>Log</h3>
                  <div className="code-panel compact"><pre><code>{log.length ? log.join("\n") : "No events yet."}</code></pre></div>
                </div>
              </div>
            </>
          ) : (
            <div className="collapsed-rail"><button className="ghost" onClick={() => setRightOpen(true)}>⚙</button><div className="rail-label">TOOLS</div></div>
          )}
        </aside>
      </div>
    </div>
  );
}

function defaultExportPath(note: Note): string {
  const safe = note.title.replace(/[^a-zA-Z0-9-_ ]+/g, "").trim().replace(/\s+/g, "-").toLowerCase() || "note";
  return `C:\\Users\\tarek\\Downloads\\${safe}.md`;
}
