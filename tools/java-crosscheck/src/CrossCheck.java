import java.io.BufferedReader;
import java.io.FileReader;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import cs.sq12phase.FullCube;
import cs.sq12phase.Sq1Access;
import org.worldcubeassociation.tnoodle.puzzle.CubePuzzle;
import org.worldcubeassociation.tnoodle.puzzle.PyraminxPuzzle;
import org.worldcubeassociation.tnoodle.puzzle.PyraminxSolver;
import org.worldcubeassociation.tnoodle.puzzle.SkewbPuzzle;
import org.worldcubeassociation.tnoodle.puzzle.SkewbSolver;
import org.worldcubeassociation.tnoodle.puzzle.TwoByTwoSolver;
import org.worldcubeassociation.tnoodle.scrambles.AlgorithmBuilder;
import org.worldcubeassociation.tnoodle.scrambles.AlgorithmBuilder.MergingMode;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle;
import org.worldcubeassociation.tnoodle.scrambles.Puzzle.PuzzleState;
import org.worldcubeassociation.tnoodle.scrambles.PuzzleRegistry;

/**
 * Recomputes every case printed by the Rust `crosscheck` example with the
 * original Java tnoodle-lib and reports where the answers differ.
 *
 * Usage: java CrossCheck rust_cases.tsv
 * Exits 1 when any case in a contract check differs.
 */
public class CrossCheck {
    private static final String NONE = "-";

    /** Per check: cases seen, cases that differ, and the first few differences. */
    private static final Map<String, int[]> counts = new LinkedHashMap<>();
    private static final Map<String, List<String>> examples = new LinkedHashMap<>();
    /** Checks with an intentional difference, read from the `Check` column of PARITY.md. */
    private static final java.util.Set<String> expected = new java.util.HashSet<>();
    private static final Pattern PARITY_ROW = Pattern.compile("^\\|\\s*`([a-z0-9-]+)`\\s*\\|");

    private static final Map<String, List<Integer>> rustLengths = new LinkedHashMap<>();
    private static final Map<String, TreeSet<String>> rustTokens = new LinkedHashMap<>();

    private static void record(String check, boolean same, String detail) {
        int[] c = counts.computeIfAbsent(check, k -> new int[2]);
        c[0]++;
        if (!same) {
            c[1]++;
            List<String> ex = examples.computeIfAbsent(check, k -> new ArrayList<>());
            if (ex.size() < 3) {
                ex.add(detail);
            }
        }
    }

    /** A fresh {@code SHA1PRNG} seeded with the hex-encoded bytes, as tnoodle seeds it. */
    private static java.security.SecureRandom sha1prng(String hexSeed) throws Exception {
        byte[] seed = new byte[hexSeed.length() / 2];
        for (int i = 0; i < seed.length; i++) {
            seed[i] = (byte) Integer.parseInt(hexSeed.substring(2 * i, 2 * i + 2), 16);
        }
        java.security.SecureRandom r = java.security.SecureRandom.getInstance("SHA1PRNG", "SUN");
        r.setSeed(seed);
        return r;
    }

    private static String hexOf(String s) {
        StringBuilder hex = new StringBuilder();
        for (byte b : s.getBytes(java.nio.charset.StandardCharsets.UTF_8)) hex.append(String.format("%02x", b));
        return hex.toString();
    }

    private static String toolsState(String name, java.util.Random r) {
        switch (name) {
            case "randomCube": return cs.min2phase.Tools.randomCube(r);
            case "randomLastLayer": return cs.min2phase.Tools.randomLastLayer();
            case "randomLastSlot": return cs.min2phase.Tools.randomLastSlot();
            case "randomZBLastLayer": return cs.min2phase.Tools.randomZBLastLayer();
            case "randomCornerOfLastLayer": return cs.min2phase.Tools.randomCornerOfLastLayer();
            case "randomEdgeOfLastLayer": return cs.min2phase.Tools.randomEdgeOfLastLayer();
            case "randomCrossSolved": return cs.min2phase.Tools.randomCrossSolved();
            case "randomEdgeSolved": return cs.min2phase.Tools.randomEdgeSolved();
            case "randomCornerSolved": return cs.min2phase.Tools.randomCornerSolved();
            case "superFlip": return cs.min2phase.Tools.superFlip();
            default: throw new IllegalArgumentException(name);
        }
    }

    /** The solver coordinates a Skewb or Pyraminx scramble reaches, in Java's model. */
    private static String solverState(String shortName, Puzzle puzzle, String scramble) throws Exception {
        PuzzleState state = puzzle.getSolvedState().applyAlgorithm(scramble);
        if (shortName.equals("skewb")) {
            SkewbSolver.SkewbSolverState s = ((SkewbPuzzle.SkewbState) state).toSkewbSolverState();
            return s.perm + "," + s.twst;
        }
        PyraminxSolver.PyraminxSolverState s = ((PyraminxPuzzle.PyraminxState) state).toPyraminxSolverState();
        return s.edgePerm + "," + s.edgeOrient + "," + s.cornerOrient + "," + s.tips;
    }

    private static String orNone(String s) {
        return s == null ? NONE : s.trim();
    }

    private static int moveCount(String alg) {
        alg = alg.trim();
        return alg.isEmpty() || alg.equals(NONE) ? 0 : alg.split("\\s+").length;
    }

    private static String canonicalize(Puzzle puzzle, String alg) {
        try {
            AlgorithmBuilder ab = new AlgorithmBuilder(puzzle, MergingMode.CANONICALIZE_MOVES);
            ab.appendAlgorithm(alg);
            return ab.toString();
        } catch (org.worldcubeassociation.tnoodle.scrambles.InvalidMoveException e) {
            return "ERR";
        } catch (Throwable t) {
            return "PANIC";
        }
    }

    /**
     * The same drawing as AD-018 defines it: the same elements in the same
     * order (as a set where {@code asSet}), the same attributes, fill and
     * stroke colours exactly, every other number within 1e-9, and style
     * entries in any order. Returns the first difference, or null.
     */
    private static String drawingDiff(org.w3c.dom.Element java, org.w3c.dom.Element rust, String at, boolean asSet) {
        String here = at + "/" + java.getTagName();
        if (!java.getTagName().equals(rust.getTagName())) {
            return here + ": rust has <" + rust.getTagName() + ">";
        }
        Map<String, String> ja = attributes(java), ra = attributes(rust);
        if (!ja.keySet().equals(ra.keySet())) {
            return here + " attributes: java " + ja.keySet() + " rust " + ra.keySet();
        }
        for (String key : ja.keySet()) {
            String jv = ja.get(key), rv = ra.get(key);
            boolean same = key.equals("style") ? sameStyle(jv, rv)
                    : key.equals("fill") || key.equals("stroke") ? jv.equals(rv) : sameNumbers(jv, rv);
            if (!same) {
                return here + " " + key + ": java " + jv + " rust " + rv;
            }
        }
        if (!directText(java).equals(directText(rust))) {
            return here + " text: java " + directText(java) + " rust " + directText(rust);
        }
        List<org.w3c.dom.Element> jc = childElements(java), rc = childElements(rust);
        if (jc.size() != rc.size()) {
            return here + ": java has " + jc.size() + " children, rust " + rc.size();
        }
        if (!asSet) {
            for (int i = 0; i < jc.size(); i++) {
                String diff = drawingDiff(jc.get(i), rc.get(i), here + "[" + i + "]", false);
                if (diff != null) {
                    return diff;
                }
            }
            return null;
        }
        // Java draws Megaminx faces in HashMap order, so match each Java
        // element to an unused Rust one (AD-018).
        boolean[] used = new boolean[rc.size()];
        for (int i = 0; i < jc.size(); i++) {
            boolean found = false;
            for (int k = 0; k < rc.size() && !found; k++) {
                if (!used[k] && drawingDiff(jc.get(i), rc.get(k), here, true) == null) {
                    used[k] = true;
                    found = true;
                }
            }
            if (!found) {
                String only = jc.size() == 1 ? ": " + drawingDiff(jc.get(0), rc.get(0), here, true) : "";
                return here + ": no rust element matches java child " + i + " " + attributes(jc.get(i)) + only;
            }
        }
        return null;
    }

    private static Map<String, String> attributes(org.w3c.dom.Element e) {
        Map<String, String> out = new java.util.TreeMap<>();
        org.w3c.dom.NamedNodeMap attrs = e.getAttributes();
        for (int i = 0; i < attrs.getLength(); i++) {
            out.put(attrs.item(i).getNodeName(), attrs.item(i).getNodeValue());
        }
        return out;
    }

    private static List<org.w3c.dom.Element> childElements(org.w3c.dom.Element e) {
        List<org.w3c.dom.Element> out = new ArrayList<>();
        for (org.w3c.dom.Node n = e.getFirstChild(); n != null; n = n.getNextSibling()) {
            if (n instanceof org.w3c.dom.Element) {
                out.add((org.w3c.dom.Element) n);
            }
        }
        return out;
    }

    private static String directText(org.w3c.dom.Element e) {
        StringBuilder sb = new StringBuilder();
        for (org.w3c.dom.Node n = e.getFirstChild(); n != null; n = n.getNextSibling()) {
            if (n.getNodeType() == org.w3c.dom.Node.TEXT_NODE) {
                sb.append(n.getNodeValue());
            }
        }
        return sb.toString().trim();
    }

    private static final Pattern NUMBER = Pattern.compile("[-+]?(?:\\d+\\.?\\d*|\\.\\d+)(?:[eE][-+]?\\d+)?");

    /** The text with every number replaced by one placeholder, then the numbers. */
    private static boolean sameNumbers(String a, String b) {
        if (a.startsWith("#") || b.startsWith("#")) {
            return a.equals(b); // a colour, wherever it appears, compares exactly
        }
        List<Double> na = new ArrayList<>(), nb = new ArrayList<>();
        String sa = numbers(a, na), sb = numbers(b, nb);
        if (!sa.equals(sb) || na.size() != nb.size()) {
            return false;
        }
        for (int i = 0; i < na.size(); i++) {
            if (!(Math.abs(na.get(i) - nb.get(i)) <= 1e-9)) {
                return false;
            }
        }
        return true;
    }

    private static String numbers(String s, List<Double> out) {
        Matcher m = NUMBER.matcher(s);
        StringBuffer shape = new StringBuffer();
        while (m.find()) {
            out.add(Double.parseDouble(m.group()));
            m.appendReplacement(shape, "N");
        }
        m.appendTail(shape);
        return shape.toString();
    }

    private static boolean sameStyle(String a, String b) {
        Map<String, String> sa = style(a), sb = style(b);
        if (!sa.keySet().equals(sb.keySet())) {
            return false;
        }
        for (String key : sa.keySet()) {
            if (!sameNumbers(sa.get(key), sb.get(key))) {
                return false;
            }
        }
        return true;
    }

    private static Map<String, String> style(String s) {
        Map<String, String> out = new java.util.TreeMap<>();
        for (String entry : s.split(";")) {
            int colon = entry.indexOf(':');
            if (colon > 0) {
                out.put(entry.substring(0, colon).trim(), entry.substring(colon + 1).trim());
            }
        }
        return out;
    }

    private static org.w3c.dom.Element parseSvg(String svg) throws Exception {
        javax.xml.parsers.DocumentBuilder builder =
                javax.xml.parsers.DocumentBuilderFactory.newInstance().newDocumentBuilder();
        return builder.parse(new org.xml.sax.InputSource(new java.io.StringReader(svg))).getDocumentElement();
    }

    /** Java's drawing of the case, or ERR where Java rejects the scramble. */
    private static String javaDrawing(String shortName, String scheme, String scramble) {
        Map<String, org.worldcubeassociation.tnoodle.svglite.Color> colors = null;
        try {
            if (!scheme.equals(NONE)) {
                String[] entry = scheme.split("=");
                colors = new java.util.HashMap<>();
                colors.put(entry[0], new org.worldcubeassociation.tnoodle.svglite.Color(entry[1]));
            }
            return registry(shortName).drawScramble(scramble, colors).toString();
        } catch (org.worldcubeassociation.tnoodle.scrambles.InvalidScrambleException e) {
            return "ERR";
        } catch (Exception e) {
            return "PANIC " + e;
        }
    }

    private static String unescape(String s) {
        return s.replace("\\t", "\t").replace("\\n", "\n");
    }

    private static Puzzle registry(String shortName) {
        for (PuzzleRegistry p : PuzzleRegistry.values()) {
            if (p.getScrambler().getShortName().equals(shortName)) {
                return p.getScrambler();
            }
        }
        throw new IllegalArgumentException(shortName);
    }

    private static boolean isCube(String shortName) {
        return shortName.matches("[2-7]{3}(fast|ni|fm)?");
    }

    public static void main(String[] args) throws Exception {
        if (args.length > 1) {
            for (String row : java.nio.file.Files.readAllLines(java.nio.file.Paths.get(args[1]))) {
                Matcher m = PARITY_ROW.matcher(row);
                if (m.find()) {
                    expected.add(m.group(1));
                }
            }
        }
        CubePuzzle[] cubes = new CubePuzzle[8];
        for (int size = 2; size <= 7; size++) {
            cubes[size] = new CubePuzzle(size);
        }
        TwoByTwoSolver twoSolver = new TwoByTwoSolver();
        SkewbSolver skewbSolver = new SkewbSolver();
        PyraminxSolver pyraSolver = new PyraminxSolver();
        SkewbPuzzle skewb = new SkewbPuzzle();
        PyraminxPuzzle pyra = new PyraminxPuzzle();
        // Rust always uses fully built tables; Java builds them fully on Search.init(),
        // which SearchWCA and threephase call too (PARITY.md).
        cs.min2phase.Search.init();
        cs.min2phase.Search min2phase = new cs.min2phase.Search();
        cs.min2phase.SearchWCA min2phaseWca = new cs.min2phase.SearchWCA();

        try (BufferedReader in = new BufferedReader(new FileReader(args[0]))) {
            String line;
            while ((line = in.readLine()) != null) {
                String[] f = line.split("\t", -1);
                switch (f[0]) {
                    case "m2p-table": {
                        String java = cs.min2phase.TableHashes.all().get(f[1]);
                        record("min2phase-tables", f[2].equals(java), f[1] + " java " + java + " rust " + f[2]);
                        break;
                    }
                    case "jr-bounded": {
                        java.security.SecureRandom r = sha1prng(f[1]);
                        int bound = Integer.parseInt(f[2]);
                        StringBuilder java = new StringBuilder();
                        for (int i = 0; i < 1000; i++) {
                            java.append(i == 0 ? "" : ",").append(r.nextInt(bound));
                        }
                        record("javarandom-next-int-bounded", java.toString().equals(f[3]),
                                "seed " + f[1] + " bound " + bound);
                        break;
                    }
                    case "jr-other": {
                        java.security.SecureRandom r = sha1prng(f[1]);
                        StringBuilder java = new StringBuilder();
                        for (int i = 0; i < 1000; i++) {
                            java.append(i == 0 ? "" : ",");
                            switch (f[2]) {
                                case "int": java.append(r.nextInt()); break;
                                case "long": java.append(r.nextLong()); break;
                                case "boolean": java.append(r.nextBoolean()); break;
                                case "double": java.append(String.format("%016x", Double.doubleToLongBits(r.nextDouble()))); break;
                                case "bytes": {
                                    byte[] b = new byte[37];
                                    r.nextBytes(b);
                                    for (byte x : b) java.append(String.format("%02x", x));
                                    break;
                                }
                                default: throw new IllegalArgumentException(f[2]);
                            }
                        }
                        record("javarandom-other-methods", java.toString().equals(f[3]),
                                "seed " + f[1] + " method " + f[2]);
                        break;
                    }
                    case "canon":
                    case "canonrot": {
                        int size = Integer.parseInt(f[1]);
                        String java = canonicalize(cubes[size], f[2]);
                        record(f[0], java.equals(f[3]),
                                size + "x" + size + " " + f[2] + "\n      java: " + java + "\n      rust: " + f[3]);
                        break;
                    }
                    case "draw": {
                        String check = f[1], shortName = f[2], scheme = f[3];
                        String scramble = unescape(f[4]), rust = unescape(f[5]);
                        String java = javaDrawing(shortName, scheme, scramble);
                        String diff;
                        if (java.equals("ERR") || rust.equals("ERR") || java.startsWith("PANIC")) {
                            diff = java.equals(rust) ? null : "java " + (java.equals("ERR") || java.startsWith("PANIC") ? java : "draws it")
                                    + ", rust " + (rust.equals("ERR") ? "ERR" : "draws it");
                        } else {
                            try {
                                diff = drawingDiff(parseSvg(java), parseSvg(rust), "", shortName.equals("minx"));
                            } catch (Exception e) {
                                diff = "unparsable: " + e.getMessage();
                            }
                        }
                        record(check, diff == null, shortName + " '" + f[4] + "'"
                                + (scheme.equals(NONE) ? "" : " scheme " + scheme) + "\n      " + diff);
                        break;
                    }
                    case "222": {
                        TwoByTwoSolver.TwoByTwoState s = new TwoByTwoSolver.TwoByTwoState();
                        s.permutation = Integer.parseInt(f[1]);
                        s.orientation = Integer.parseInt(f[2]);
                        String solve = orNone(twoSolver.solveIn(s, 11));
                        String exact = orNone(twoSolver.generateExactly(s, 11));
                        record("222-solve", solve.equals(f[3]), line + "\n      java: " + solve);
                        record("222-generate", exact.equals(f[4]), line + "\n      java: " + exact);
                        boolean reaches;
                        try {
                            TwoByTwoSolver.TwoByTwoState got = ((CubePuzzle.CubeState) cubes[2].getSolvedState()
                                    .applyAlgorithm(f[4])).toTwoByTwoState();
                            reaches = moveCount(f[4]) == 11 && got.permutation == s.permutation
                                    && got.orientation == s.orientation;
                        } catch (Exception e) {
                            reaches = false;
                        }
                        record("222-generate-reaches-state", reaches, line);
                        break;
                    }
                    case "skewb": {
                        SkewbSolver.SkewbSolverState s = new SkewbSolver.SkewbSolverState();
                        s.perm = Integer.parseInt(f[1]);
                        s.twst = Integer.parseInt(f[2]);
                        // Java picks among optimal solutions at random, so compare
                        // the optimal length and check Rust's moves on Java's model.
                        String solve = orNone(skewbSolver.solveIn(s, 11));
                        record("skewb-optimal-length", moveCount(solve) == moveCount(f[3]),
                                line + "\n      java: " + solve);
                        boolean reaches;
                        boolean solves;
                        try {
                            PuzzleState state = skewb.getSolvedState().applyAlgorithm(f[4]);
                            SkewbSolver.SkewbSolverState got = ((SkewbPuzzle.SkewbState) state).toSkewbSolverState();
                            reaches = moveCount(f[4]) == 11 && got.perm == s.perm && got.twst == s.twst;
                            solves = state.applyAlgorithm(f[3]).isSolved();
                        } catch (Exception e) {
                            reaches = false;
                            solves = false;
                        }
                        record("skewb-generate-reaches-state", reaches, line);
                        record("skewb-solve-solves", solves, line);
                        break;
                    }
                    case "pyram": {
                        PyraminxSolver.PyraminxSolverState s = new PyraminxSolver.PyraminxSolverState();
                        s.edgePerm = Integer.parseInt(f[1]);
                        s.edgeOrient = Integer.parseInt(f[2]);
                        s.cornerOrient = Integer.parseInt(f[3]);
                        s.tips = Integer.parseInt(f[4]);
                        String solve = orNone(pyraSolver.solveIn(s, 20, false));
                        record("pyram-optimal-length", moveCount(solve) == moveCount(f[5]),
                                line + "\n      java: " + solve);
                        boolean reaches;
                        boolean solves;
                        try {
                            PuzzleState state = pyra.getSolvedState().applyAlgorithm(f[6]);
                            PyraminxSolver.PyraminxSolverState got =
                                    ((PyraminxPuzzle.PyraminxState) state).toPyraminxSolverState();
                            reaches = moveCount(f[6]) == 11 + s.unsolvedTips()
                                    && got.edgePerm == s.edgePerm && got.edgeOrient == s.edgeOrient
                                    && got.cornerOrient == s.cornerOrient && got.tips == s.tips;
                            solves = state.applyAlgorithm(f[5]).isSolved();
                        } catch (Exception e) {
                            reaches = false;
                            solves = false;
                        }
                        record("pyram-generate-reaches-state", reaches, line);
                        record("pyram-solve-solves", solves, line);
                        break;
                    }
                    case "sq1": {
                        int[] v = new int[5];
                        for (int i = 0; i < 5; i++) {
                            v[i] = Integer.parseInt(f[1 + i]);
                        }
                        FullCube c1 = Sq1Access.cube(v[0], v[1], v[2], v[3], v[4]);
                        FullCube c2 = Sq1Access.cube(v[0], v[1], v[2], v[3], v[4]);
                        String solution = orNone(new cs.sq12phase.Search().solution(c1, cs.sq12phase.Search.INVERSE_SOLUTION));
                        String optimal = orNone(new cs.sq12phase.Search().solutionOpt(c2, 10, cs.sq12phase.Search.INVERSE_SOLUTION));
                        // Both sides end with a separator space; the app trims it.
                        record("sq1-solution", solution.equals(f[6].trim()), line + "\n      java: " + solution);
                        record("sq1-solution-opt", optimal.equals(f[7].trim()), line + "\n      java: " + optimal);
                        break;
                    }
                    case "m2p-search":
                    case "m2p-opt": {
                        String java = min2phase.solution(f[1], Integer.parseInt(f[2]), Long.parseLong(f[3]),
                                Long.parseLong(f[4]), Integer.parseInt(f[5]));
                        String check = f[0].equals("m2p-opt") ? "min2phase-search-optimal" : "min2phase-search";
                        record(check, java.equals(f[6]), line + "\n      java: " + java);
                        break;
                    }
                    case "m2p-wca": {
                        String first = f[2].equals(NONE) ? null : f[2];
                        String last = f[3].equals(NONE) ? null : f[3];
                        String java = min2phaseWca.solution(f[1], 21, 60000, 0, cs.min2phase.Search.INVERSE_SOLUTION, first, last);
                        record("min2phase-search-wca", java.equals(f[4]), line + "\n      java: " + java);
                        break;
                    }
                    case "m2p-next": {
                        StringBuilder java = new StringBuilder(min2phase.solution(f[1], 21, 100000, 0, 0));
                        java.append("|").append(min2phase.numberOfProbes()).append("/").append(min2phase.length());
                        for (int i = 0; i < 3; i++) {
                            java.append("|").append(min2phase.next(100000, 0, 0));
                            java.append("|").append(min2phase.numberOfProbes()).append("/").append(min2phase.length());
                        }
                        record("min2phase-next", java.toString().equals(f[2]), line + "\n      java: " + java);
                        break;
                    }
                    case "m2p-error": {
                        String java = min2phase.solution(f[1], 21, 100000, 0, 0);
                        record("min2phase-errors", java.equals(f[2]), line + "\n      java: " + java);
                        break;
                    }
                    case "m2p-tools": {
                        java.security.SecureRandom r = sha1prng(hexOf("tools-" + f[1]));
                        cs.min2phase.Tools.setRandomSource(r);
                        StringBuilder java = new StringBuilder();
                        for (int i = 0; i < 500; i++) {
                            java.append(i == 0 ? "" : ",").append(toolsState(f[1], r));
                        }
                        record("min2phase-tools", java.toString().equals(f[2]), f[1]);
                        break;
                    }
                    case "m2p-from-scramble": {
                        String java = cs.min2phase.Tools.fromScramble(f[1]);
                        record("min2phase-from-scramble", java.equals(f[2]), line + "\n      java: " + java);
                        break;
                    }
                    case "seeded": {
                        String shortName = f[1];
                        String seed = f[2];
                        String[] rust = f[3].replace("\\n", "\n").split("\\|\\|", -1);
                        if (shortName.matches("333(ni|fm)?")) {
                            String[] java = org.worldcubeassociation.tnoodle.puzzle.SeededThreeByThree.scrambles(shortName, seed, 20);
                            record("seeded-three-family", Arrays.equals(java, rust),
                                    shortName + " seed '" + seed + "'\n      java: " + Arrays.toString(java) + "\n      rust: " + Arrays.toString(rust));
                            break;
                        }
                        Puzzle puzzle = registry(shortName);
                        String[] java = puzzle.generateSeededScrambles(seed, 20);
                        if (shortName.equals("skewb") || shortName.equals("pyram")) {
                            boolean same = f[3].equals(f[4]);
                            for (int i = 0; i < 20 && same; i++) {
                                same = moveCount(java[i]) == moveCount(rust[i])
                                        && solverState(shortName, puzzle, java[i]).equals(solverState(shortName, puzzle, rust[i]));
                            }
                            record("seeded-skewb-pyram", same, shortName + " seed '" + seed + "'\n      java: "
                                    + Arrays.toString(java) + "\n      rust: " + Arrays.toString(rust));
                            break;
                        }
                        record("seeded-identical", Arrays.equals(java, rust),
                                shortName + " seed '" + seed + "'\n      java: " + Arrays.toString(java) + "\n      rust: " + Arrays.toString(rust));
                        break;
                    }
                    case "scramble": {
                        String shortName = f[1];
                        String scramble = f[2].replace("\\n", "\n");
                        Puzzle puzzle = registry(shortName);
                        String detail = shortName + ": " + scramble;
                        PuzzleState state;
                        try {
                            state = puzzle.getSolvedState().applyAlgorithm(scramble);
                        } catch (Exception e) {
                            record("scramble-valid", false, detail + " (" + e.getMessage() + ")");
                            break;
                        }
                        record("scramble-valid", true, detail);
                        record("scramble-not-too-close",
                                state.solveIn(puzzle.getWcaMinScrambleDistance() - 1) == null, detail);
                        if (isCube(shortName)) {
                            // NI scrambles end with a random orientation that tnoodle
                            // appends after canonicalizing: Rw/Uw/Fw turns on 3x3, x/y/z
                            // rotations on 4x4, and 3Rw/3Uw/3Fw turns on 5x5.
                            String suffix = shortName.equals("333ni") ? "[RUF]w"
                                    : shortName.equals("444ni") ? "[xyz]"
                                    : shortName.equals("555ni") ? "3[RUF]w" : "(?!)";
                            String moves = scramble.replaceAll("(\\s+" + suffix + "[2']?)+$", "");
                            record("scramble-canonical", canonicalize(puzzle, moves).equals(moves), detail);
                        }
                        rustLengths.computeIfAbsent(shortName, k -> new ArrayList<>()).add(moveCount(scramble));
                        rustTokens.computeIfAbsent(shortName, k -> new TreeSet<>())
                                .addAll(Arrays.asList(scramble.trim().split("\\s+")));
                        break;
                    }
                    default:
                        throw new IllegalArgumentException("unknown case: " + f[0]);
                }
            }
        }

        boolean failed = false;
        System.out.println("check                           cases  differ");
        for (Map.Entry<String, int[]> e : counts.entrySet()) {
            boolean listed = expected.contains(e.getKey());
            String status = e.getValue()[1] == 0 ? "OK" : listed ? "expected" : "FAIL";
            failed |= e.getValue()[1] != 0 && !listed;
            System.out.printf("%-30s %6d %7d  %s%n", e.getKey(), e.getValue()[0], e.getValue()[1], status);
        }

        // Lengths and move tokens next to what Java itself generates.
        System.out.println();
        System.out.println("puzzle    rust min/avg/max      java min/avg/max      moves Java never uses");
        Random r = new Random(1);
        for (Map.Entry<String, List<Integer>> e : rustLengths.entrySet()) {
            Puzzle puzzle = registry(e.getKey());
            List<Integer> java = new ArrayList<>();
            TreeSet<String> javaTokens = new TreeSet<>();
            // A reference sample for the length table only; capped so a large
            // JUDGE_COUNT does not make Java generate thousands of 3x3 scrambles.
            for (int i = 0; i < Math.min(4 * e.getValue().size(), 200); i++) {
                String s = puzzle.generateWcaScramble(r);
                java.add(moveCount(s));
                javaTokens.addAll(Arrays.asList(s.trim().split("\\s+")));
            }
            TreeSet<String> extra = new TreeSet<>(rustTokens.get(e.getKey()));
            extra.removeAll(javaTokens);
            System.out.printf("%-9s %-21s %-21s %s%n", e.getKey(), stats(e.getValue()), stats(java),
                    extra.isEmpty() ? "-" : extra);
        }

        for (Map.Entry<String, List<String>> e : examples.entrySet()) {
            System.out.println();
            System.out.println("first differences in " + e.getKey() + ":");
            for (String ex : e.getValue()) {
                System.out.println("  - " + ex);
            }
        }
        System.exit(failed ? 1 : 0);
    }

    private static String stats(List<Integer> xs) {
        int min = Integer.MAX_VALUE, max = 0;
        double sum = 0;
        for (int x : xs) {
            min = Math.min(min, x);
            max = Math.max(max, x);
            sum += x;
        }
        return String.format("%d/%.1f/%d", min, sum / xs.size(), max);
    }
}
