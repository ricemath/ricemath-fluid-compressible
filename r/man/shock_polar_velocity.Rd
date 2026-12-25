% Made by r/tools/generate.py. Do not edit.
\name{shock_polar_velocity}
\alias{shock_polar_velocity}
\alias{shock_polar_velocity_f32}
\title{shock polar velocity}
\description{Tells you the two parts of the speed behind a slanted shock so you can draw how the flow changes direction.}
\usage{
shock_polar_velocity(gamma, mach, beta)
shock_polar_velocity_f32(gamma, mach, beta)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{mach}{the Mach number}
\item{beta}{the wave angle in radians}
}
\value{A named vector of numbers: u, v.}
