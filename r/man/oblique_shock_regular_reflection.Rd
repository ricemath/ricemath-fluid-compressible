% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_regular_reflection}
\alias{oblique_shock_regular_reflection}
\alias{oblique_shock_regular_reflection_f32}
\title{oblique shock regular reflection}
\description{Tells you the flow state after a slanted shock hits a flat wall and a second shock turns the flow back along the wall.}
\usage{
oblique_shock_regular_reflection(gamma, mach, beta, branch)
oblique_shock_regular_reflection_f32(gamma, mach, beta, branch)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{mach}{the Mach number}
\item{beta}{the wave angle in radians}
\item{branch}{the shock branch: "weak" or "strong"}
}
\value{A named vector of numbers: deflection, intermediate_mach, reflected_wave_angle, wall_angle, downstream_mach, pressure_ratio.}
