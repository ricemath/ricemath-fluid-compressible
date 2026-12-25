package com.ricemath.fluidcompressible;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;

/** Offline packaging metadata and release policy checks. */
public final class PackagingTest {
    private PackagingTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String required(Element parent, String tag) {
        var nodes = parent.getElementsByTagName(tag);
        check(nodes.getLength() > 0, "missing Maven field " + tag);
        String value = nodes.item(0).getTextContent().trim();
        check(!value.isBlank(), "empty Maven field " + tag);
        return value;
    }

    /** Check metadata and the workflow without downloading anything.
     * @param args unused
     * @throws Exception on malformed metadata or release policy */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var pom = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile()).getDocumentElement();
        check(required(pom, "groupId").equals("com.ricemath"), "groupId");
        check(required(pom, "artifactId").equals("ricemath-fluid-compressible"), "artifactId");
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"").matcher(Files.readString(Path.of("Cargo.toml")));
        check(version.find() && required(pom, "version").equals(version.group(1)), "Cargo version mismatch");
        for (String tag : new String[] {"name", "description", "url", "developers", "scm", "connection", "developerConnection"}) {
            required(pom, tag);
        }
        var licenses = pom.getElementsByTagName("license");
        check(licenses.getLength() == 2, "both licenses required");
        check(required((Element) licenses.item(0), "name").equals("MIT"), "MIT license");
        check(required((Element) licenses.item(1), "name").equals("Apache-2.0"), "Apache license");
        check(pom.getElementsByTagName("dependency").getLength() == 0, "no Java dependency");
        String xml = Files.readString(Path.of("java/pom.xml"));
        check(xml.contains("maven-source-plugin") && xml.contains("jar-no-fork"), "source jar");
        check(xml.contains("maven-javadoc-plugin") && xml.contains("<goal>jar</goal>"), "javadoc jar");
        String workflow = Files.readString(Path.of(".github/workflows/maven.yml"));
        check(workflow.contains("tags: ['v*']") && workflow.contains("  workflow_dispatch:"), "triggers");
        String publish = workflow.split("\n  publish:\n", 2)[1];
        check(publish.contains("if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"), "publish tag guard");
        check(publish.contains("environment: maven-central"), "publish environment");
        for (String line : workflow.lines().toList()) {
            if (!line.strip().startsWith("- uses:")) continue;
            check(line.matches("\\s*- uses: [\\w.-]+/[\\w.-]+@[a-f0-9]{40} # .+"), "action pin: " + line);
            check(!line.contains("uses: ricemath/") && !line.contains("/.github/workflows/"), "foreign workflow");
        }
        String cRelease = Files.readString(Path.of(".github/workflows/c-release.yml"));
        var targets = Pattern.compile("- target: ([^\\s]+)\\s+os: ([^\\s]+)").matcher(cRelease);
        int count = 0;
        var seen = new java.util.HashSet<String>();
        while (targets.find()) {
            // The C release also has Windows ARM64 and x86-64 level archives; Java ships five baseline natives only.
            if (targets.group(1).equals("aarch64-pc-windows-msvc") || !seen.add(targets.group(1))) continue;
            check(workflow.contains("target: " + targets.group(1) + "\n            os: " + targets.group(2)), "native runner " + targets.group(1));
            count++;
        }
        check(count == 5 && workflow.contains("needs: [assemble, replay]"), "all platforms tested before publishing");
        System.out.println("packaging: Maven metadata, version, five runners, tag-only publish and pinned actions passed");
    }
}
