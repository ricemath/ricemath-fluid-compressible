package com.ricemath.fluidcompressible;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A native failure, with a Java-owned copy of every C error-detail field. */
public final class FluidCompressibleException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The low-byte C error kind, exposed as a type rather than a numeric status. */
    public enum Kind {
        /** Successful status, used only by the decoder. */ OK,
        /** Input is outside its domain. */ INVALID_INPUT,
        /** No finite result exists. */ NO_VALUE,
        /** Solver did not converge. */ NO_CONVERGENCE,
        /** Null output pointer. */ NULL_POINTER,
        /** Rust panic at the C boundary. */ PANIC,
        /** Unrecognized native failure. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix is not valid. */ BAD_CORRELATION,
        /** The only output has no correct standard deviation. */ UNAVAILABLE;

        static Kind fromCode(int code) {
            return switch (code & 255) {
                case 0 -> OK; case 1 -> INVALID_INPUT; case 2 -> NO_VALUE;
                case 3 -> NO_CONVERGENCE; case 4 -> NULL_POINTER; case 5 -> PANIC;
                case 7 -> BAD_STD_DEV; case 8 -> BAD_CORRELATION; case 9 -> UNAVAILABLE;
                default -> UNKNOWN_ERROR;
            };
        }
    }

    /** Copied C detail code. */
    private final int code;
    /** Copied C detail set. */
    private final int set;
    /** Copied C detail expected. */
    private final long expected;
    /** Copied C detail found. */
    private final long found;
    /** Copied C detail index. */
    private final long index;
    /** Copied C detail expectedValue. */
    private final double expectedValue;
    /** Copied C detail foundValue. */
    private final double foundValue;
    /** Copied C detail field. */
    private final String field;
    /** Copied C detail reason. */
    private final String reason;

    FluidCompressibleException(int status, MemorySegment detail) {
        super(Kind.fromCode(status) + ": " + detail.asSlice(48, 32).getString(0)
                + ": " + detail.asSlice(80, 128).getString(0));
        code = detail.get(ValueLayout.JAVA_INT, 0);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.asSlice(48, 32).getString(0);
        reason = detail.asSlice(80, 128).getString(0);
    }

    /** Build a failure raised by the binding itself, with the native kind code and no numeric detail.
     * @param status native kind code
     * @param field input or output name
     * @param reason explanation */
    FluidCompressibleException(int status, String field, String reason) {
        super(Kind.fromCode(status) + ": " + field + ": " + reason);
        code = status;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    /** Get the typed failure.
     * @return error kind */
    public Kind kind() { return Kind.fromCode(code); }
    /** Get the C detail code for diagnostics.
     * @return encoded detail code */
    public int code() { return code; }
    /** Get the C validity flags. Bits 1, 2, 4, 8, 16 mark expected, found, index and values.
     *
     * @return validity bit mask */
    public int set() { return set; }
    /** Get the zero-based C argument position.
     * @return position, or -1 if absent */
    public int position() { return (code >>> 8) - 1; }
    /** Get the expected count.
     * @return unsigned 64-bit bits, valid when set bit 1 is present */
    public long expected() { return expected; }
    /** Get the found count.
     * @return unsigned 64-bit bits, valid when set bit 2 is present */
    public long found() { return found; }
    /** Get the failing index.
     * @return unsigned 64-bit bits, valid when set bit 4 is present */
    public long index() { return index; }
    /** Get the expected real value.
     * @return value, valid when set bit 8 is present */
    public double expectedValue() { return expectedValue; }
    /** Get the found real value.
     * @return value, valid when set bit 16 is present */
    public double foundValue() { return foundValue; }
    /** Get the core argument name.
     * @return copied field text */
    public String field() { return field; }
    /** Get the failure explanation.
     * @return copied reason text */
    public String reason() { return reason; }
}
