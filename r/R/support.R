rm_number <- function(x, name) {
  if (!is.numeric(x) && !identical(x, NA)) {
    rm_stop(1L, "invalid_input", name, "not a number")
  }
  if (length(x) != 1L) {
    rm_stop(1L, "invalid_input", name, "not one value")
  }
  as.double(x)
}

rm_choice <- function(x, name, choices) {
  index <- if (is.character(x) && length(x) == 1L) match(x, choices) else NA_integer_
  if (is.na(index)) {
    rm_stop(1L, "invalid_input", name, paste("use one of:", paste(choices, collapse = ", ")))
  }
  index - 1L
}

# The pipeline input of the C struct: a list or a named vector with the 11 fields, as 11 numbers in order.
rm_pipeline_input <- function(input) {
  fields <- c("sg", "t_avg", "length", "diameter", "p1", "p2", "z_avg", "efficiency", "viscosity", "t_std", "p_std")
  if (!is.list(input) && !is.numeric(input)) rm_stop(1L, "invalid_input", "input", "not a list of numbers")
  if (is.null(names(input)) || !all(fields %in% names(input))) {
    rm_stop(1L, "invalid_input", "input", paste("use the names:", paste(fields, collapse = ", ")))
  }
  vapply(fields, function(f) rm_number(input[[f]], f), numeric(1L), USE.NAMES = FALSE)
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

# ---- uncertain inputs: S3 objects of class "uncertain" with accessors nominal(), std_dev()
# and, optionally, covariance(); the caller supplies the accessors and the operators.

rm_accessor <- function(name, x, caller) {
  for (cls in class(x)) {
    f <- get0(paste0(name, ".", cls), envir = caller, mode = "function")
    if (!is.null(f)) return(f)
  }
  get0(name, envir = caller, mode = "function")
}

rm_is_uncertain <- function(x) inherits(x, "uncertain")

rm_reject_batch <- function(x, name) {
  if (is.list(x) && !rm_is_uncertain(x) && any(vapply(x, rm_is_uncertain, logical(1L)))) {
    stop(structure(class = c("ricemath_type_error", "error", "condition"),
      list(message = paste0(name, ": an uncertain element in a batch is not supported; pass scalars"),
           call = NULL, argument = name)))
  }
}

rm_propagate <- function(native, names, reals, codes = list()) {
  caller <- parent.frame(2L)
  n <- length(reals)
  for (i in seq_len(n)) if (!rm_is_uncertain(reals[[i]])) rm_reject_batch(reals[[i]], names[i])
  uncertain <- vapply(reals, rm_is_uncertain, logical(1L))
  values <- numeric(n)
  stds <- numeric(n)
  for (i in seq_len(n)) {
    if (uncertain[i]) {
      values[i] <- rm_number(rm_accessor("nominal", reals[[i]], caller)(reals[[i]]), names[i])
      stds[i] <- rm_number(rm_accessor("std_dev", reals[[i]], caller)(reals[[i]]), "std_dev")
    } else {
      values[i] <- rm_number(reals[[i]], names[i])
    }
  }
  corr <- numeric(0L)
  found <- FALSE
  m <- diag(n)
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i == j || !uncertain[i] || !uncertain[j] || !(stds[i] > 0) || !(stds[j] > 0)) next
    cov <- rm_accessor("covariance", reals[[i]], caller)
    if (is.null(cov)) next
    r <- as.double(cov(reals[[i]], reals[[j]])) / (stds[i] * stds[j])
    m[i, j] <- r
    found <- found || r != 0
  }
  if (found) corr <- as.double(t(m))
  answer <- do.call(.Call, c(list(native, values, stds, corr), codes))
  if (answer[[2L]] != 0L) {
    position <- answer[[3L]]
    input <- if (position >= 0L && position < n) names[position + 1L] else NA_character_
    argument <- if (answer[[2L]] == 7L) "std_dev" else if (!is.na(input)) input else answer[[10L]]
    reason <- if (answer[[2L]] == 7L && !is.na(input)) paste0(input, ": ", answer[[5L]]) else answer[[5L]]
    rm_stop(answer[[2L]], answer[[4L]], argument, reason)
  }
  note <- answer[[6L]]
  if (bitwAnd(note, 255L) == 2L || is.na(answer[[1L]]) || is.nan(answer[[1L]])) {
    rm_stop(9L, "unavailable", "output", "the output has no correct standard deviation")
  }
  if (bitwAnd(note, 255L) == 1L) {
    position <- note %/% 256L - 1L
    who <- if (position >= 0L && position < n) names[position + 1L] else "an input"
    warning(structure(
      class = c(paste0("near_limit_", who), "near_limit", "ricemath_near_limit", "warning", "condition"),
      list(message = paste0(who, ": ", answer[[7L]]), call = NULL, argument = who)
    ))
  }
  result <- answer[[1L]]
  gradient <- answer[[8L]]
  for (i in which(uncertain)) {
    nom <- rm_accessor("nominal", reals[[i]], caller)(reals[[i]])
    result <- eval(quote(result + g * (x - nom)),
                   list(result = result, g = gradient[i], x = reals[[i]], nom = nom), caller)
  }
  result
}
