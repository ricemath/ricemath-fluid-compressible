% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_max_deflection}
\alias{oblique_shock_max_deflection}
\alias{oblique_shock_max_deflection_f32}
\title{oblique shock max deflection}
\description{Tells you the largest turn that an attached slanted shock can make at a given Mach number. A wedge that turns the flow more makes a detached shock (a curved shock that stands off the wedge).}
\usage{
oblique_shock_max_deflection(gamma, mach)
oblique_shock_max_deflection_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The largest turning angle (radian).}
