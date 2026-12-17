block <- function(lines, mark) {
  start <- which(lines == mark)[1L] + 3L
  end <- start + which(lines[start:length(lines)] == "```")[1L] - 2L
  lines[start:end]
}

test_that("the example of the user page gives the output of the page", {
  lines <- readLines("../../README.md")
  code <- parse(text = block(lines, "<!-- example -->"))
  output <- capture.output(for (expression in code) {
    value <- withVisible(eval(expression, new.env()))
    if (value$visible) print(value$value)
  })
  expect_identical(output, block(lines, "<!-- output -->"))
})
