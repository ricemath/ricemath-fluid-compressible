% Made by r/tools/generate.py. Do not edit.
\name{shock_polar_pressure}
\alias{shock_polar_pressure}
\alias{shock_polar_pressure_f32}
\title{shock polar pressure}
\description{Tells you the turn and pressure rise behind a slanted shock so you can draw the possible downstream states.}
\usage{
shock_polar_pressure(gamma, mach, beta)
shock_polar_pressure_f32(gamma, mach, beta)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{mach}{the Mach number}
\item{beta}{the wave angle in radians}
}
\value{A named vector of numbers: deflection, pressure_ratio.}
