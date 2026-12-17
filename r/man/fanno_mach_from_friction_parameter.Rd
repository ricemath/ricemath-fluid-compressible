% Made by r/tools/generate.py. Do not edit.
\name{fanno_mach_from_friction_parameter}
\alias{fanno_mach_from_friction_parameter}
\alias{fanno_mach_from_friction_parameter_f32}
\title{fanno mach from friction parameter}
\description{Tells you the Mach number at a place in a duct when you know how much friction length is left before Mach 1. One value fits two Mach numbers, so you choose one.}
\usage{
fanno_mach_from_friction_parameter(gamma, value, regime)
fanno_mach_from_friction_parameter_f32(gamma, value, regime)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{value}{(no unit): the friction parameter. It is finite and at least 0. On the supersonic branch it is below a finite limit that depends on gamma.}
\item{regime}{("subsonic" or "supersonic"): which of the two possible answers you want. The subsonic answer is below Mach 1. The supersonic answer is above Mach 1.}
}
\value{The Mach number (no unit) on the branch that you chose.}
