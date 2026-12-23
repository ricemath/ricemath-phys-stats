package com.ricemath.physstats;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.Element;

/** Offline checks for Maven Central metadata and the crate version. */
public final class PackagingTest {
    private PackagingTest() {}

    /** Validate the published coordinates and attached documentation.
     * @param args unused
     * @throws Exception if metadata is invalid
     */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Element project = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile())
            .getDocumentElement();
        require(value(project, "groupId").equals("com.ricemath"), "groupId");
        require(value(project, "artifactId").equals("ricemath-phys-stats"), "artifactId");
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"")
            .matcher(Files.readString(Path.of("Cargo.toml")));
        require(version.find() && value(project, "version").equals(version.group(1)), "Cargo version");
        for (String field : List.of("name", "description", "url", "licenses", "developers", "scm")) {
            require(!value(project, field).isBlank(), field);
        }
        require(value(project, "url").equals("https://ricemath.com"), "project URL");
        require(project.getElementsByTagName("dependency").getLength() == 0, "No dependencies");
        require(project.getElementsByTagName("license").getLength() == 2, "Two licenses");
        String xml = Files.readString(Path.of("java/pom.xml"));
        for (String field : List.of("MIT", "Apache-2.0", "connection", "developerConnection",
                "maven-source-plugin", "jar-no-fork", "maven-javadoc-plugin")) {
            require(xml.contains(field), field);
        }
        System.out.println("Java POM: Maven Central metadata and Cargo version passed");
    }

    private static String value(Element project, String name) {
        var node = project.getElementsByTagName(name).item(0);
        require(node != null, name);
        return node.getTextContent().strip();
    }

    private static void require(boolean condition, String field) {
        if (!condition) throw new AssertionError("Invalid POM: " + field);
    }
}
