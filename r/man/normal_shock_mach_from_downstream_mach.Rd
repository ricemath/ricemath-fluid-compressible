% Made by r/tools/generate.py. Do not edit.
\name{normal_shock_mach_from_downstream_mach}
\alias{normal_shock_mach_from_downstream_mach}
\alias{normal_shock_mach_from_downstream_mach_f32}
\title{normal shock mach from downstream mach}
\description{Tells you how fast the flow was before a straight shock, when you know its Mach number after the shock.}
\usage{
normal_shock_mach_from_downstream_mach(gamma, mach2)
normal_shock_mach_from_downstream_mach_f32(gamma, mach2)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach2}{(no unit): the Mach number after the shock. It is finite and above sqrt((gamma - 1) / (2 gamma)). It is at most 1.}
}
\value{The Mach number before the shock (no unit), at least 1.}
