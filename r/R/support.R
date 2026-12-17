rm_number <- function(x, name) {
  if (!is.numeric(x) && !identical(x, NA)) {
    rm_stop(1L, "invalid input", name, "not a number")
  }
  if (length(x) != 1L) {
    rm_stop(1L, "invalid input", name, "not one value")
  }
  as.double(x)
}

rm_choice <- function(x, name, choices) {
  index <- if (is.character(x) && length(x) == 1L) match(x, choices) else NA_integer_
  if (is.na(index)) {
    rm_stop(1L, "invalid input", name, paste("use one of:", paste(choices, collapse = ", ")))
  }
  index - 1L
}

rm_stop <- function(kind, kind_name, argument, reason) {
  message <- paste0(kind_name, if (!is.na(argument)) paste0(": ", argument),
                    if (nzchar(reason)) paste0(" (", reason, ")"))
  stop(structure(
    class = c("ricemath_error", "error", "condition"),
    list(message = message, call = NULL, kind = kind, kind_name = kind_name,
         argument = argument, reason = reason)
  ))
}

# answer is list(value, kind, zero-based argument position, kind name, reason)
rm_result <- function(answer, arguments) {
  if (answer[[2L]] != 0L) {
    position <- answer[[3L]]
    argument <- if (position >= 0L) arguments[position + 1L] else NA_character_
    rm_stop(answer[[2L]], answer[[4L]], argument, answer[[5L]])
  }
  answer[[1L]]
}

rm_version <- function() .Call(r_version)

rm_error_kind <- function(code) .Call(r_error_kind, as.integer(code))

rm_error_kind_name <- function(code) .Call(r_error_kind_name, as.integer(code))

rm_status_name <- function(status) .Call(r_status_name, as.integer(status))
