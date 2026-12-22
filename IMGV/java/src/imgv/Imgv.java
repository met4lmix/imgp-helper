package imgv;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.Closeable;
import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Call IMGV (Image viewer) from Java 8 or later, with no other library.
 *
 * <pre>
 * Imgv imgv = Imgv.locate();                 // or new Imgv(new File("C:/Apps/IMGV/imgv.exe"))
 * imgv.open(new File("D:/photos/a.jpg"));   // show a picture in the viewer
 * try (Imgv.Session s = imgv.mcp()) {       // the MCP server, for file work
 *     Object info = s.call("image_info", Imgv.args("path", "D:/photos/a.jpg"));
 *     s.call("resize", Imgv.args("path", "D:/photos/a.jpg", "percent", 50, "out", "D:/photos/a-small.jpg"));
 * }
 * </pre>
 */
public final class Imgv {
    private final File exe;

    public Imgv(File exe) {
        this.exe = exe;
    }

    public File executable() {
        return exe;
    }

    /**
     * Find imgv: system property {@code imgv.exe}, then {@code IMGV_HOME}, then beside this
     * library's JAR, then the PATH.
     */
    public static Imgv locate() throws IOException {
        String name = System.getProperty("os.name", "").toLowerCase().contains("win") ? "imgv.exe" : "imgv";
        List<File> candidates = new ArrayList<File>();
        String prop = System.getProperty("imgv.exe");
        if (prop != null) candidates.add(new File(prop));
        String home = System.getenv("IMGV_HOME");
        if (home != null) candidates.add(new File(home, name));
        try {
            File jar = new File(Imgv.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            File dir = jar.isFile() ? jar.getParentFile() : jar;
            candidates.add(new File(dir, name));
        } catch (Exception ignored) {
            // no code source (unusual class loader): skip this place
        }
        String path = System.getenv("PATH");
        if (path != null) {
            for (String d : path.split(File.pathSeparator)) candidates.add(new File(d, name));
        }
        for (File f : candidates) {
            if (f.isFile()) return new Imgv(f);
        }
        throw new IOException("IMGV was not found. Set -Dimgv.exe=<path to " + name + "> or IMGV_HOME.");
    }

    /** Open a picture (or a folder) in a new IMGV window; does not wait for it. */
    public Process open(File picture) throws IOException {
        return new ProcessBuilder(exe.getAbsolutePath(), picture.getAbsolutePath()).start();
    }

    /** Register IMGV as an image viewer with the system; returns IMGV's message. */
    public String registerDefaultViewer() throws IOException, InterruptedException {
        Process p = new ProcessBuilder(exe.getAbsolutePath(), "--register").redirectErrorStream(true).start();
        String out = readAll(p);
        if (p.waitFor() != 0) throw new IOException(out.trim());
        return out.trim();
    }

    /** Start {@code imgv mcp} and complete the MCP handshake. */
    public Session mcp() throws IOException {
        return new Session(exe);
    }

    /** {@code args("path", p, "percent", 50)} → an ordered map for {@link Session#call}. */
    public static Map<String, Object> args(Object... kv) {
        if (kv.length % 2 != 0) throw new IllegalArgumentException("args needs key/value pairs");
        Map<String, Object> m = new LinkedHashMap<String, Object>();
        for (int i = 0; i < kv.length; i += 2) m.put(String.valueOf(kv[i]), kv[i + 1]);
        return m;
    }

    private static String readAll(Process p) throws IOException {
        StringBuilder sb = new StringBuilder();
        BufferedReader r = new BufferedReader(new InputStreamReader(p.getInputStream(), StandardCharsets.UTF_8));
        String line;
        while ((line = r.readLine()) != null) sb.append(line).append('\n');
        return sb.toString();
    }

    /** One running MCP server. Calls are sequential; close it when done. */
    public static final class Session implements Closeable {
        private final Process process;
        private final BufferedWriter in;
        private final BufferedReader out;
        private long nextId = 1;

        Session(File exe) throws IOException {
            process = new ProcessBuilder(exe.getAbsolutePath(), "mcp").redirectError(ProcessBuilder.Redirect.INHERIT).start();
            in = new BufferedWriter(new OutputStreamWriter(process.getOutputStream(), StandardCharsets.UTF_8));
            out = new BufferedReader(new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8));
            Map<String, Object> client = args("name", "imgv-java", "version", "2.0.0");
            request("initialize", args("protocolVersion", "2025-06-18", "capabilities", new LinkedHashMap<String, Object>(), "clientInfo", client));
            send("{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}");
        }

        /** The tool list as parsed JSON (a List of Maps). */
        @SuppressWarnings("unchecked")
        public List<Object> tools() throws IOException {
            Map<String, Object> r = (Map<String, Object>) request("tools/list", new LinkedHashMap<String, Object>());
            return (List<Object>) r.get("tools");
        }

        /**
         * Call a tool. Returns its result as parsed JSON (Map, List, String, Double, Boolean or
         * null); throws {@link ImgvException} with IMGV's message when the tool fails.
         */
        @SuppressWarnings("unchecked")
        public Object call(String tool, Map<String, Object> arguments) throws IOException {
            Map<String, Object> r = (Map<String, Object>) request("tools/call", args("name", tool, "arguments", arguments));
            List<Object> content = (List<Object>) r.get("content");
            String text = content == null || content.isEmpty() ? "" : String.valueOf(((Map<String, Object>) content.get(0)).get("text"));
            if (Boolean.TRUE.equals(r.get("isError"))) throw new ImgvException(text);
            return Json.parse(text);
        }

        private Object request(String method, Map<String, Object> params) throws IOException {
            long id = nextId++;
            send("{\"jsonrpc\":\"2.0\",\"id\":" + id + ",\"method\":" + Json.write(method) + ",\"params\":" + Json.write(params) + "}");
            while (true) {
                String line = out.readLine();
                if (line == null) throw new IOException("IMGV stopped (exit " + exitCode() + ")");
                if (line.trim().isEmpty()) continue;
                @SuppressWarnings("unchecked")
                Map<String, Object> msg = (Map<String, Object>) Json.parse(line);
                Object rid = msg.get("id");
                if (!(rid instanceof Number) || ((Number) rid).longValue() != id) continue; // not our reply
                if (msg.containsKey("error")) throw new ImgvException(String.valueOf(((Map<?, ?>) msg.get("error")).get("message")));
                return msg.get("result");
            }
        }

        private void send(String json) throws IOException {
            in.write(json);
            in.write('\n');
            in.flush();
        }

        private String exitCode() {
            try {
                return String.valueOf(process.exitValue());
            } catch (IllegalThreadStateException e) {
                return "still running";
            }
        }

        @Override
        public void close() throws IOException {
            try {
                in.close();
            } finally {
                try {
                    process.waitFor();
                } catch (InterruptedException e) {
                    process.destroy();
                    Thread.currentThread().interrupt();
                }
            }
        }
    }

    /** A tool that ran but failed; the message is IMGV's, written for people. */
    public static final class ImgvException extends IOException {
        private static final long serialVersionUID = 1L;

        public ImgvException(String message) {
            super(message);
        }
    }
}
