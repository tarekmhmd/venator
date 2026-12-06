import { useState } from "react";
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

export default function App() {
  const [jobId, setJobId] = useState<string | null>(null);
  const [log, setLog] = useState<string[]>([]);

  const append = (line: string) => setLog((previous) => [...previous, line]);

  async function startJob() {
    const channel = new Channel<JobEvent>();
    channel.onmessage = (event) => {
      switch (event.type) {
        case "started":
          setJobId(event.job_id);
          append(`started ${event.job_id}`);
          break;
        case "stage":
          append(`stage: ${event.stage}`);
          break;
        case "progress":
          append(`progress: ${event.stage} ${event.done}/${event.total ?? "?"}`);
          break;
        case "partial":
          append(event.text);
          break;
        case "done":
          append(`done: note ${event.note_id} in ${event.elapsed_ms} ms`);
          setJobId(null);
          break;
        case "failed":
          append(`failed: ${event.message}`);
          setJobId(null);
          break;
        case "cancelled":
          append("cancelled");
          setJobId(null);
          break;
      }
    };

    try {
      const id = await invoke<string>("start_job", {
        request: {
          source: "sample-meeting.wav",
          language: "en",
          title: "Sample note",
        },
        onEvent: channel,
      });
      append(`queued ${id}`);
    } catch (error) {
      append(`invoke failed: ${String(error)}`);
    }
  }

  async function cancelJob() {
    if (!jobId) {
      return;
    }
    const cancelled = await invoke<boolean>("cancel_job", { jobId });
    append(cancelled ? `cancel requested for ${jobId}` : `job ${jobId} already finished`);
  }

  return (
    <main className="app">
      <h1>Venator</h1>
      <p>Local-first meeting notes. The Rust shell currently runs mock engines.</p>
      <div className="actions">
        <button onClick={startJob}>Start sample job</button>
        <button onClick={cancelJob} disabled={!jobId}>
          Cancel
        </button>
      </div>
      <pre className="log">{log.join("\n")}</pre>
    </main>
  );
}
