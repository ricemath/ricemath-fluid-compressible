% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach}
\alias{normal_shock_mach}
\alias{normal_shock_mach_f32}
\title{normal shock mach}
\description{Tells you how fast the gas moves after a straight shock, as a Mach number. You need it to know the flow behind a shock.}
\usage{
normal_shock_mach(gamma, mach)
normal_shock_mach_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound, before the shock. It is finite and at least 1.}
}
\value{The ratio the Mach number after the shock (no unit).}
