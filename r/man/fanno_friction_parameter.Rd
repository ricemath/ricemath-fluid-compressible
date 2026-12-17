% Made by r/tools/generate.py. Do not edit.
\name{fanno_friction_parameter}
\alias{fanno_friction_parameter}
\alias{fanno_friction_parameter_f32}
\title{fanno friction parameter}
\description{Tells you how much duct (friction length over diameter) the flow needs to reach Mach 1 from a given Mach number. You need it to find the longest duct that does not choke the flow.}
\usage{
fanno_friction_parameter(gamma, mach)
fanno_friction_parameter_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and greater than 0.}
}
\value{The ratio the friction parameter (no unit), a measure of the duct length that is left before Mach 1 (no unit).}
