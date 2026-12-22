package imgv;

import java.io.File;
import java.util.List;
import java.util.Map;

/** Self-check: java -cp imgv-java.jar;out-test imgv.ImgvCheck <imgv exe> <picture> <work folder> */
public final class ImgvCheck {
    public static void main(String[] a) throws Exception {
        Imgv imgv = new Imgv(new File(a[0]));
        File pic = new File(a[1]);
        File work = new File(a[2]);
        work.mkdirs();
        try (Imgv.Session s = imgv.mcp()) {
            List<Object> tools = s.tools();
            check(tools.size() == 12, "tools: " + tools.size());
            @SuppressWarnings("unchecked")
            Map<String, Object> info = (Map<String, Object>) s.call("image_info", Imgv.args("path", pic));
            check(((Number) info.get("width")).intValue() > 0, "width");
            File out = new File(work, "java ảnh nhỏ.png");
            @SuppressWarnings("unchecked")
            Map<String, Object> r = (Map<String, Object>) s.call("resize", Imgv.args("path", pic, "width", 120, "out", out));
            check(out.isFile() && ((Number) r.get("width")).intValue() == 120, "resize");
            try {
                s.call("resize", Imgv.args("path", pic, "width", 999999, "out", new File(work, "x.png")));
                check(false, "an oversized resize must fail");
            } catch (Imgv.ImgvException expected) {
                check(expected.getMessage().contains("Maximum resolution"), "error text: " + expected.getMessage());
            }
        }
        check(Json.write(Json.parse("{\"a\":[1,\"x\\\"y\",true,null]}")).equals("{\"a\":[1.0,\"x\\\"y\",true,null]}"), "json round trip");
        System.out.println("ImgvCheck passed");
    }

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
}
